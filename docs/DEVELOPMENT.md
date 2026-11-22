# 项目开发流程

> 状态：Phase 0（设计/文档）完成；应用代码尚未开始。
> 本文是 Orbit Hub 的日常开发手册。产品决策以 [`../DECISIONS.md`](../DECISIONS.md) 为准。

---

## 1. 原则

1. **决策先行。** 先读 `DECISIONS.md`，再写代码；冲突时停下来问，不静默改设计。
2. **先 spike 后铺量。** Win 钩子和透明窗口是成败点，先用最小实验验证，再搭 UI。
3. **小步提交。** 一个提交只做一件事；能单独回滚。
4. **文档是完成的一部分。** 行为/配置/IPC/UI 变了，对应文档必须同步。
5. **AI 可以写，人必须审。** Vibe coding 提高速度，不降低验证标准。
6. **Windows 行为只能在 Windows 上验收。** Linux 上的构建不等于 Windows 可用。

---

## 2. 当前阶段

- **Phase 0 — 设计/文档：完成（2026-10-25）；设计审查修订（2026-10-26，32 条结案：DI-01..27 + N1..N5）。**
- **Phase 1a — Linux spike 准备：完成（2026-11-22）。** `spikes/` 工作区三个纯逻辑 crate + 217 hermetic 单测；仍无 `package.json` / `src-tauri/` 应用脚手架。
- **开发方式（A-004，2026-11-22 修订）：全部开发在 Linux**，用 `cargo-xwin` 交叉编译 / CI `windows-latest` 出 Windows 包；Windows 11 24H2 只作运行时/手测靶机（零工具链）。
- 下一步是 **Phase 1b-0 栈决策 spike**（GPUI 候选，A-007 pending-spike）→ 1b 三个 Windows spike（3/3/2 天，真机），不是直接铺 UI。A-001 前端栈仍锁定 Tauri；GPUI 须 spike 通过 + 维护者宣布才 superseded。

---

## 3. 阶段计划

### Phase 1 — 技术 spike（先做，可丢弃）

目标：用最小代码回答“能不能做”，不追求产品化。

Phase 1 拆成 **1a（Linux 准备）→ 1b（Windows 真机执行）**（2026-11-22 确定；不放宽 Q-009 的门槛与 3/3/2 时间盒）。1b 先做 **1b-0 栈决策 spike**（GPUI 候选，A-007），再做下面 1.1–1.3 三个真机验证项。

#### 1.0 Linux spike 准备（Phase 1a，本机现在做）

在 `spikes/` Cargo 工作区抽出**平台无关纯逻辑**并配 Linux 可跑单测，降低 1b 真机时间盒风险。**不搭 Tauri 应用脚手架**（仍等 1b 结案，Q-009）。

- `spikes/core/platform-logic/`：钩子按键分类状态机、`session.lock`/clean-exit/安全模式判定、`CommandLineBuilder`（argv 转义 + cmd 元字符）。文件/平台 IO 走 trait 注入。
- `spikes/core/data-logic/`：配置类型/校验/迁移/round-trip（按 `DATA-MODEL.md`）、搜索排序/matchTier/去重/拼音首字母层（按 `SEARCH.md`）。
- `spikes/core/provider-logic/`：Everything IPC 报文封装、Listary 请求/响应类型 + URL、Explorer `search-ms:` URL、探测缓存/退避。传输走 trait + mock，测试不联网。
- `spikes/harness/{win-hook,tauri-window,provider-icon}/`：三个 Windows spike 最小骨架 + README + log 模板（1b 填充/运行）。

约束：core crate 不依赖 Windows API；`cargo test` 在 Linux 全绿；测试 hermetic（不联网、不碰真实系统）；`thiserror` 类型化错误；不在用户/OS 输入上 `unwrap`；`cargo fmt`/`clippy -D warnings` 干净。1b 结案后把 core 纯逻辑提升进 `src-tauri/`（platform-logic→`platform/`+`state/`+`launch/`；data-logic→`config/`+`search/`；provider-logic→`search/providers`），harness 可丢弃。

**1a 退出：** 三个 core crate 单测覆盖判据并通过、fmt/clippy 干净、harness 骨架就位。1a 完成不解除 1b 真机门槛。

#### 1b-0 栈决策 spike（GPUI 候选，A-007，~2 工作日，先于 1.2）

2026-11-22 提案：评估用 **Rust + GPUI（全 Rust，单二进制，无 WebView2）** 替代 A-001 的前端层（Tauri/React/TS）。**A-001 仍锁定 Tauri**；只有本 spike 按判据通过、维护者宣布后，A-001 才 superseded。Win32 后端逻辑与 `spikes/core/*` 217 单测与栈无关，保持不变。

- 代码：`spikes/harness/gpui-window/`（最小 GPUI 环窗口）；Linux 用 `cargo-xwin` 交叉编译 `x86_64-pc-windows-msvc`，或 CI `windows-latest` 出 exe。
- 判据（详见 `DECISIONS.md` A-007）：① 能交叉编译/CI 出可运行 exe；② 透明+无边框+环大小+置顶+不占任务栏，光标所在监视器光标处，每屏 DPI，工作区 clamp；③ 内透明区点击吞掉关闭/外穿透关闭；④ 热键后焦点 100/100，`AttachThreadInput` 重试一次，失败不显示+toast，关闭归还焦点；⑤ 裸 Win/Win+S 经 platform-logic 触发 + 托盘 + Alt+Space 兜底；⑥ 按 `TESTING.md` §6 量内存/热键到可见，重定 Q-005 基线。
- 失败形态：A-001 Tauri 维持；或同 spike 评估 iced/egui/裸 Win32+Skia。
- 1.1 钩子 / 1.3 provider 与栈无关，可与本 spike 并行。本 spike 不放宽 Q-009。

#### 1.1 Win 钩子 spike

验证：

- 裸 Win 单击开/关主环；
- Win+S 打开 Search；
- Win+E / Win+L / Win+Tab / Win+Shift+S / Win+D 等组合不被破坏；
- 不会卡住 Win 键；
- 用未分配 VK 屏蔽 Start，不吞掉所有组合再回放；
- IME 组合期间不误触发；
- 全屏游戏/视频、提权窗口前台、RDP、锁屏下的行为；
- 崩溃/异常退出后 `session.lock` 能停用接管；按住 Esc 能跳过；
- 焦点获取 100/100（与窗口 spike 共测）；
- 关机/注销/重启后不进入安全模式；
- 60s 自愈重装；Alt+Space 冲突提示；提权前台 Start 是否闪现。

**退出标准：** 连续 100 次 Win/Win+S 触发无卡键；常用 Win 组合全部正常；焦点 100/100；异常退出后下一次启动进入安全模式；关机不误判；失败时能干净降级到组合键 + 托盘。

#### 1.2 Tauri 窗口 spike

验证：

- 透明、无边框、置顶、不占任务栏的 launcher 窗口；
- 以光标为圆心出现，工作区 clamp，多显示器/每屏 DPI；
- 关闭后焦点还给上一个窗口；
- 点击语义：窗口内透明区吞掉并关闭；窗口外穿透并关闭；
- 焦点获取失败：重试一次→不显示 + toast；
- 普通可缩放的 settings 窗口；
- WebView2 透明背景/圆角/阴影的实际观感（不做桌面模糊）；
- 空闲内存/热键到可见的初测（含 `msedgewebview2` 子进程）。

**退出标准：** 1440p/4K、100%/150%/200% DPI 下位置正确；无闪烁；焦点恢复稳定；点击语义与文档一致；内存有可比较的数字。

#### 1.3 Provider / 图标 spike

验证：

- Everything IPC（不做 HTTP）；
- Listary 7 HTTP（默认 38431，需手动开启 API）；
- Explorer `search-ms:` This PC 兜底；
- provider 状态检测（Connected / Not running / API disabled / IPC denied）+ 探测缓存；
- Shell 图标提取（exe/lnk/UWP/folder）；
- favicon `/favicon.ico` 抓取/缓存/字母头像。

**退出标准：** 三种 provider 各自的成功/失败路径都能在设置页显示；图标无布局跳动；Everything 管理员运行的 UIPI 失败能被识别。

### Phase 2 — 脚手架

- Tauri 2 + React/TS/Vite/Tailwind/Motion/Zustand；
- `tauri-specta` 类型化 IPC；
- 配置读写/校验/迁移/热重载；
- i18n 两套 catalog；
- 主题 token + Ring 空壳（List 进 v0.2）；
- 托盘、单实例、`session.lock`、日志；
- GitHub Actions（Windows）+ 测试骨架。

### Phase 3 — v0.1 功能

按依赖顺序：

1. 六胶囊 + Ring 静态交互 + 数字/方向/Enter/Esc；
2. 设置页骨架（7 页 + Appearance/About 最小版）+ 四类叶子条目 CRUD + 校验；
3. 应用索引（Start Menu/UWP/App Paths）；
4. Search 浮层 + 分组/动作 + 拼音首字母；
5. Everything(IPC)/Listary/Explorer provider；
6. Terminal 四胶囊 + 管理员；
7. 图标/favicon + 缓存；
8. 双语 + 主题 token（Dark/Light/System + accent + reduced motion）；
9. 便携模式 + NSIS 安装包；
10. 手测矩阵 + 性能收口。

### Phase 4 — 加固

- 性能预算达标；
- 可访问性（键盘/焦点/reduced motion/高对比度/ARIA）；
- 崩溃恢复、日志/诊断；
- 安装包/便携版/卸载保留配置；
- 文档/截图/README 更新；
- 发布 v0.1.0。

### v0.2（不在 v1）

自动更新、Windows Search sidecar、List 主题（含读屏逃生舱）、局部 Acrylic 模糊、favicon `<link>` 解析、条目拖拽排序、全拼、拖拽添加、recents/pin、Steam/Epic、token 主题包、每项浏览器、替代文件管理器、Playwright E2E、arm64。

### Android

不同技术栈、不同仓库；等 Windows 版成熟后再讨论。本仓库不包含 Android 代码。

---

## 4. 日常工作流

每个任务按这个顺序：

1. **选任务**：milestone/issue，确认在 v1 范围内。
2. **读契约**：`DECISIONS.md` + 相关 docs（UX/ARCH/DATA/SEARCH）。
3. **写计划**：1–2 句目标；列出要改的文件；列出验证命令；列出风险。
4. **实现最小切片**：先让主路径工作，再加边界。
5. **验证**：Rust/Vitest/tsc/lint/fmt/clippy；Windows 原生行为手测。
6. **更新文档**：行为、配置、IPC、UI、决策。
7. **自审 diff**：范围、死代码、secret、v0.2 泄漏。
8. **提交/分支**：Conventional Commits；必要时开 PR（v1 前仅维护者）。
9. **记录手测**：Windows 版本、UAC 状态、结果。

---

## 5. 分支、提交、版本

- 主干开发：`main` 保持可构建。
- 分支：`spike/...`、`feat/...`、`fix/...`、`docs/...`；一个分支只做一件事。
- 提交：Conventional Commits，例如：
  - `feat(ring): add cursor-centered placement`
  - `fix(hook): mask start menu on Win+S`
  - `docs(decisions): lock v1 search provider order`
- 不 force-push `main`；不 `reset --hard` / `clean -fdx` 未经确认。
- 版本：SemVer；`CHANGELOG.md` 用 Keep a Changelog；tag `v0.x.y`。
- v1 前不收外部 PR；维护者仍走分支 + 自审。

---

## 6. AI / Vibe coding 工作流

### 6.1 上下文包

每次让 AI 改代码，至少给它：

- `AGENTS.md`
- `DECISIONS.md`
- 本任务相关的 `docs/`（架构/UX/数据/搜索）
- 目标文件 + 现有测试
- 验收标准和验证命令

不要只给一句“做个星环”。上下文越短，AI 越容易发明需求。

### 6.2 Prompt 模板

```text
Task: <one sentence>
Constraints: <DECISIONS IDs, platform, v1 only>
Files: <expected files>
Acceptance: <observable behavior + tests>
Verification: <commands to run>
Do not: <v0.2 scope, telemetry, new deps, redesign>
```

### 6.3 审查 AI 产出

- 逐行读 diff；不理解的代码不提交。
- 检查是否偷偷引入 v0.2 功能、网络请求、遥测、提权、第三方主题代码。
- 检查是否绕过了 IPC（前端直接调 Win32）。
- 检查是否硬编码了颜色/文案。
- 检查测试是否真的覆盖验收标准。
- 运行命令；不要相信“已经通过”的口头声明。

### 6.4 视觉迭代

- UI 在 Vite/浏览器里快速迭代；
- 原生窗口/钩子必须在 Windows 24H2 上截图/手测；
- 动效检查 60fps、reduced motion、窗口隐藏暂停；
- 星环几何/动效改动要同时更新 `docs/UX.md`。

### 6.5 防止“AI 改嗨了”

- 一次只让它改一个模块；
- 明确“不要重构无关文件”；
- 变更超过 ~300 行时拆任务；
- 新依赖必须给理由；
- 任何“顺手加的”功能默认拒绝。

---

## 7. 环境与工具

| 环境 | 用途 |
|---|---|
| Arch Linux（当前开发机，与 Win11 双系统） | **全部开发**：Rust 编码/单测、`spikes/core/*` 纯逻辑单测、`cargo-xwin` 交叉编译 Windows exe、文档、图；（A-001 Tauri 栈时）Vite/浏览器 UI |
| Windows 11 24H2（同一台机器，真机） | **仅运行时/手测靶机，零工具链**：钩子、UAC、多屏、IME、焦点、安装包手测；不在其上开发（A-004） |
| GitHub Actions `windows-latest` | CI、NSIS/便携 ZIP、发布草稿；GPUI 栈时也可在此出 exe |
| 可选 VM | 仅参考性冒烟，不能替代真机行为验证（A-004） |

工具链（脚手架落地时锁定版本）：

- Rust stable、`cargo fmt`、`clippy`；`cargo-xwin` + `x86_64-pc-windows-msvc` target（Linux 交叉编译 Windows，A-004）；
- （A-001 Tauri 栈）Node.js 22 LTS+、pnpm、Tauri 2 CLI、WebView2（Windows 11 自带）；
- （A-007 GPUI 候选，pending-spike）`gpui` 0.2.2 + `windows` crate；无 Node/WebView2。

---

## 8. 验证命令

脚手架落地后按 `package.json` / `Cargo.toml` 校准；当前只是计划：

```bash
pnpm install
pnpm lint
pnpm exec tsc --noEmit
pnpm test
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
pnpm tauri build
```

**Phase 1a — `spikes/` 工作区（现在 Linux 可跑）：**

```bash
cd spikes
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

core crate 单测必须 hermetic（不联网、不碰真实系统）；Windows-gated harness 代码本机不编译/运行，留 1b 真机。

**Phase 1b-0 — GPUI 候选交叉编译（Linux 出 Windows exe，A-004/A-007）：**

```bash
# 一次性：装 Windows target + cargo-xwin（需可写 RUSTUP_HOME/CARGO_HOME）
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin --locked
# 在 spikes/harness/gpui-window/ 下交叉编译
cargo xwin build --release --target x86_64-pc-windows-msvc
```

产物 exe 拷到 Windows 11 24H2 真机运行手测；Linux/VM 构建不等于 Windows 行为验证。CI `windows-latest` 是另一条出包路径。

最低合并门槛：

- `tsc`、lint、Vitest、`cargo test` 全绿；
- `cargo fmt` / `clippy -D warnings` 干净；
- Windows 原生行为有手测记录；
- 没有新增 warning / secret / v0.2 代码。

---

## 9. 完成定义（DoD）

任务只有满足以下条件才算完成：

- [ ] 验收标准逐条满足；
- [ ] 相关测试新增/通过；
- [ ] `tsc` / lint / fmt / clippy / test 通过；
- [ ] Windows 手测记录（原生行为）；
- [ ] 性能预算未被破坏；
- [ ] 文档已更新（决策/UX/数据/架构/搜索）；
- [ ] 无遥测、无静默提权、无后台联网；
- [ ] 无 v0.2 范围泄漏；
- [ ] Conventional Commit。

---

## 10. 文档维护

- `DECISIONS.md` 是契约；`docs/` 是展开说明；README 是对外概览。
- 行为变化 → 更新 `docs/UX.md` 或 `docs/ARCHITECTURE.md`。
- schema 变化 → 更新 `docs/DATA-MODEL.md` + 迁移。
- provider/ranking 变化 → 更新 `docs/SEARCH.md`。
- 决策变化 → 先改 `DECISIONS.md`，再改文档/图。
- 图：改 `docs/diagrams/*.json`，用 Archify 重生成 `docs/diagrams/` 的 HTML；不要手改 HTML。
- 新文档要加到 `docs/README.md` 索引。

---

## 11. 决策变更流程

1. 在 `DECISIONS.md` 追加一条 dated entry（新 ID 或 superseded 说明）。
2. 写清原因、影响面、迁移、测试、发布影响。
3. 更新相关 `docs/`。
4. 如涉及架构/状态，更新 `docs/diagrams/` 并重生成 HTML。
5. 不删除旧决策；保留历史。

---

## 12. Issue / 里程碑 / 标签

建议标签：

- `area:platform`、`area:ui`、`area:search`、`area:settings`、`area:docs`
- `type:spike`、`type:bug`、`type:feature`、`type:docs`
- `priority:p0`、`priority:p1`、`priority:p2`
- `status:blocked`、`status:needs-design`

里程碑：

- `Phase 1 — spikes`
- `v0.1`
- `v0.2`
- `Android`（未来，不在本仓库）

Issue 模板建议字段：目标、验收、平台、复现步骤、日志、是否 v1 范围。

---

## 13. 发布

见 [`RELEASE.md`](RELEASE.md)。简述：

- NSIS per-user + 便携 ZIP；
- 不签名 + SHA256 + SmartScreen 说明；
- v0.2 才做自动更新；
- tag `v*` 生成 draft release；
- 发布前跑完整手测矩阵。

---

## 14. 当前 Open Questions

2026-10-26 审查的 32 条（DI-01..27 + N1..N5）已全部结案，逐条去向见 [`DEVELOPMENT-ISSUES.md`](DEVELOPMENT-ISSUES.md)。新增范围/冲突先加到本节，再决定是否进 `DECISIONS.md`。

---

## 15. Phase 1 检查清单

### Linux 准备（Phase 1a，本机）— 完成（2026-11-22）

- [x] `spikes/core/platform-logic`：钩子分类、session-lock/clean-exit/安全模式、CommandLineBuilder 单测通过（74）；
- [x] `spikes/core/data-logic`：配置校验/迁移/round-trip、排序/matchTier/去重/拼音首字母单测通过（89）；
- [x] `spikes/core/provider-logic`：Everything IPC 封装、Listary 类型/URL、Explorer URL、探测缓存/退避单测通过（54，hermetic）；
- [x] `cargo test --workspace`（217）/ `fmt` / `clippy -D warnings` 全绿；
- [x] 三个 harness 骨架 + README + log 模板就位；
- [x] core 不依赖 Windows API；不搭 Tauri 脚手架。

### 栈决策（1b-0，GPUI 候选，A-007）— pending-spike

- [ ] Linux `cargo-xwin` 或 CI 出可运行 exe；
- [ ] 透明/无边框/环大小/置顶/不占任务栏；光标圆心 + clamp + 每屏 DPI；
- [ ] 内吞 / 外穿透点击语义；
- [ ] 焦点 100/100；失败不显示 + toast；关闭归还；
- [ ] 裸 Win/Win+S 触发 + 托盘 + Alt+Space 兜底；
- [ ] 内存/热键到可见实测，重定 Q-005；
- [ ] 维护者按判据宣布 pass/fail → 决定是否 superseded A-001。

### Hook（1b，Windows 真机）

- [ ] 裸 Win 开/关；
- [ ] Win+S 开 Search；
- [ ] Alt+Space 兜底；冲突时提示；
- [ ] Win+E/L/Tab/Shift+S/D 正常；
- [ ] 无卡键；
- [ ] Start 不闪出（提权前台允许闪现，需记录）；
- [ ] IME 组合不误触；
- [ ] 全屏/提权/RDP/锁屏；
- [ ] 焦点 100/100；
- [ ] 关机/注销/重启后不进入安全模式；
- [ ] 60s 自愈重装；
- [ ] `session.lock` 安全模式；
- [ ] 启动按住 Esc 跳过。

### Window

- [ ] 透明/无边框/置顶/不占任务栏；
- [ ] 光标圆心 + clamp；
- [ ] 多屏/DPI；
- [ ] 焦点归还；焦点失败不显示 + toast；
- [ ] 窗口内吞 / 窗口外穿透；
- [ ] 无桌面模糊，CSS 底盘正常；
- [ ] settings 窗口正常；
- [ ] 内存（含子进程）/显示延迟初测。

### Provider / Icons

- [ ] Everything IPC；
- [ ] Everything 管理员运行的 UIPI 失败识别；
- [ ] Listary HTTP；
- [ ] Explorer 兜底；
- [ ] 状态检测 + 探测缓存；
- [ ] Shell 图标；
- [ ] favicon/字母头像；
- [ ] 缓存路径。
