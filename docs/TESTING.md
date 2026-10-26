# 测试策略

> 目标：在不拖慢 vibe coding 的前提下，守住钩子、启动、搜索、配置四条主路径。
> 命令以脚手架落地后的 `package.json` / `Cargo.toml` 为准。

---

## 1. 测试金字塔

```text
        manual Windows smoke        ← 钩子/窗口/提权/IME/多屏，必须
      Rust unit + Vitest            ← 逻辑/排序/配置/解析，CI 必跑
    typecheck + lint + fmt/clippy   ← 每次提交
```

v1 **不做 Playwright E2E**；用 Rust/Vitest 单测 + Windows 手测矩阵覆盖。v0.2 再补 E2E。

---

## 2. 命令（计划）

```bash
pnpm test                 # Vitest
pnpm exec tsc --noEmit
pnpm lint
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

CI 在 `windows-latest` 上跑以上命令 + `tauri build`。

---

## 3. Rust 单测

优先覆盖“纯逻辑 + 平台边界”：

| 模块 | 用例 |
|---|---|
| `config` | 解析/校验/迁移/原子写/备份/非法 JSON/未来版本/重复 id |
| `catalog` | lnk 解析、UWP AUMID、App Paths、去重、排除 uninstall、watcher 防抖 |
| `search` | 去抖/取消/queryId、分组/上限、精确>前缀>模糊、策展优先 |
| `search::providers` | Everything 成功/失败、Listary 端口/状态、Explorer fallback、超时 |
| `icons` | Shell 图标失败兜底、favicon 超时/404/字母头像、缓存 key |
| `platform::launch` | 路径/参数校验、runas 失败、wt/conhost 选择、URL scheme 拒绝 |
| `state` | session.lock 正常/异常、安全模式、单实例 |

平台 API 用 trait/注入 mock；不要求 CI 上真的有 Everything/Listary。

---

## 4. Vitest

| 区域 | 用例 |
|---|---|
| ranking | 分组、上限、空组隐藏、queryId 丢弃过期结果 |
| i18n | 两套 catalog key 对齐、缺失回退 en、无硬编码文案 |
| theme | token 完整性、reduced motion、布局切换不丢状态 |
| config UI | 条目编辑器字段/校验/重复警告 |
| hotkeys | combo 解析/冲突提示/重置 |
| search UI | IME composition 不触发、键盘动作、右键菜单 |

---

## 5. Windows 手测矩阵

每个 release candidate 至少跑一遍：

| 维度 | 值 |
|---|---|
| OS | Windows 11 24H2（主）、25H2（若可用） |
| 架构 | x64 |
| UAC | 开 / 关 |
| 显示器 | 单屏 / 双屏 / 不同 DPI（100/150/200%） |
| 输入 | 英文 / 中文 IME / 组合输入 |
| 全屏 | 桌面 / 全屏视频 / 全屏游戏（若可） |
| Provider | Everything 运行/未运行/管理员；Listary API 开/关；都没有 |
| 安装 | NSIS 安装版 / 便携 ZIP |
| Shell | Explorer 正常运行 / 重启后 |

### 5.1 钩子

- [ ] 裸 Win 开/关主环；快速连按 100 次无卡键；
- [ ] Win+S 开 Search；
- [ ] Alt+Space 兜底；
- [ ] Win+E / Win+L / Win+Tab / Win+Shift+S / Win+D 正常；
- [ ] Start 不闪出；
- [ ] 中文 IME 组合不误触发/不误执行；
- [ ] 全屏应用前台按策略抑制；
- [ ] 提权窗口前台；
- [ ] RDP / 锁屏 / 睡眠恢复；
- [ ] 强杀进程后 Win 键回 Start；下次启动安全模式；
- [ ] 启动按住 Esc 跳过接管。

### 5.2 窗口

- [ ] 光标处出现，贴边/贴任务栏 clamp；
- [ ] 双屏 DPI 切换后位置正确；
- [ ] 关闭后焦点还给上一个窗口；
- [ ] 点环外关闭；
- [ ] settings 窗口可缩放/记忆尺寸；
- [ ] 全屏不抢焦点。

### 5.3 搜索/启动

- [ ] 应用/文件/网页分组与上限；
- [ ] Shift+Enter 所在文件夹；
- [ ] Ctrl+Enter 管理员；
- [ ] Ctrl+C 复制；
- [ ] URL/搜索引擎；
- [ ] 无 provider 提示；
- [ ] Everything 管理员时诊断；
- [ ] Listary 端口/API 关闭诊断；
- [ ] 文件不存在/快捷方式损坏的提示。

### 5.4 终端

- [ ] cmd / PowerShell 普通；
- [ ] cmd / PowerShell 管理员（UAC 开/关）；
- [ ] Windows Terminal 已装/未装；
- [ ] cwd 生效；
- [ ] wt 失败退 conhost。

### 5.5 配置/主题/语言

- [ ] 手改 JSON 热重载；
- [ ] 坏 JSON 不白屏；
- [ ] 导入/导出；
- [ ] 便携模式 `.\data`；
- [ ] 中英切换即时；
- [ ] 深浅色/强调色；
- [ ] reduced motion。

---

## 6. 性能检查

| 指标 | 方法 | 预算 |
|---|---|---|
| 冷启动 | 秒表/日志 | <2s |
| 热键到可见 | 日志时间戳/录屏 | <100ms |
| 空闲内存 | 任务管理器/Process Explorer | <150MB |
| 应用搜索 | 日志 | <30ms |
| 文件首屏 | 日志（Everything 热） | <300ms |
| 安装包 | 文件大小 | <30MB |

连续测 3 次取中位数；记录 Windows 版本/硬件。

---

## 7. CI 门禁

- `cargo fmt --check`、`clippy -D warnings`、`cargo test`；
- `tsc --noEmit`、lint、Vitest；
- `tauri build` 成功；
- 产物上传 + SHA256；
- 无 secret/大文件泄漏。

CI 不能替代 Windows 手测；钩子/窗口改动必须在真机/VM 上跑矩阵。

---

## 8. 缺陷报告

包含：

- 版本/commit、Windows build、UAC 状态；
- 显示器/DPI、输入法；
- 复现步骤、期望/实际；
- 日志（`%LOCALAPPDATA%\OrbitHub\logs`）；
- 是否安装 Everything/Listary、是否管理员运行；
- 截图/录屏（钩子/窗口问题尤其需要）。

不要贴含敏感路径/命令行的完整日志；先脱敏。
