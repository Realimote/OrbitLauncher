# Orbit Hub v1 已定决策清单

> 状态：**v1 锁定（2026-10-25）**
>  owner：项目维护者
>  适用范围：Windows 11 版 `OrbitHub` 仓库
>  关联图：[运行时架构](orbit-hub-runtime.html) · [星环/搜索状态机](orbit-hub-state.html)

这份清单是 v1 的契约。`AGENTS.md`、`docs/` 和代码都必须与它一致。

**怎么读：**

- `P-` 产品与范围；`A-` 平台与架构；`T-` 触发与安全；`U-` 交互与视觉；
- `D-` 数据与配置；`S-` 搜索与启动；`G-` 设置与本地化；`Q-` 打包与质量；
- `X-` 维护者接受的小默认；`B-` v0.2 backlog。
- **locked** 表示 v1 不再讨论；要改必须追加一条带日期的变更记录，并同步更新文档/图。

---

## 1. 产品与范围

### P-001 · 产品定位 — locked
Orbit Hub（环聚）是 Windows 11 上的**独立常驻托盘启动器**，不是 shell 替换、不是 PowerToys Run/Flow Launcher 插件，也不接管任务栏/开始菜单本身。它只接管用户指定的热键。

### P-002 · 受众与开源策略 — locked
自用优先、开源（MIT）。**v1 发布前不接受外部 PR**；Issue 和设计反馈欢迎。v1 之后如接收贡献，再加轻量 CLA/DCO，以便未来换协议。

### P-003 · 系统基线 — locked
Windows 11 **23H2+**，开发/验证基线 **24H2 / 25H2**，**x64**。不支持 Windows 10。arm64 暂不承诺，等有真机/需求再开。

### P-004 · 双主题身份 — locked
**星环是第一眼**；List 是可选主题，不是默认主界面。裸 Win 打开主环，Win+S 打开 Search。`DECISIONS` 中“默认”只作为 List 主题的名字，不再表示默认启用。

### P-005 · v1 必须交付 — locked
六胶囊、Ring/List、搜索（Apps/Files/Websites/Web）、Everything/Listary/Explorer、设置页、四终端胶囊、中英双语、便携模式、NSIS 安装包、JSON 配置、图标缓存、托盘/单实例/安全模式。

### P-006 · v1 明确不做 — locked
Android、插件系统、AI/网页搜索、剪贴板历史、窗口切换、云同步、微软商店、自动更新、触摸手势、第三方布局主题代码、Windows Search、Steam/Epic 索引、拖拽到环、最近使用/搜索历史/pin。

### P-007 · Android — deferred
Android 版使用**不同技术栈、不同仓库**，本仓库不包含 Android 代码。等 Windows 版成熟后再讨论；技术栈和共享边界不在本清单内。

### P-008 · 命名与标签 — locked
产品名 `Orbit Hub`，中文副名`环聚`；可执行文件 `OrbitHub.exe`，identifier `com.orbithub.app`。六类胶囊默认英文标签（Files / Websites / Applications / Terminal / Search / Settings），用户可改名；改名后不随语言切换。

---

## 2. 平台与架构

### A-001 · Windows 技术栈 — locked
**Tauri 2 + React + TypeScript + Vite + Tailwind + Motion + Zustand + `tauri-specta`**；Rust 后端使用 `windows`、serde、tokio、notify、reqwest、tracing。Windows 与 Android 不共享 UI 技术栈。

### A-002 · 单进程、逻辑前后端分离 — locked
一个**非提权** Tauri 进程。前端只通过类型化命令/事件调用后端，不直接碰 Win32；不是本地 HTTP 服务、不是双进程。未来的“服务化”属于 v0.2+，v1 不做。

### A-003 · 双窗口 — locked
`launcher`：透明、无边框、置顶、不占任务栏、不可缩放，光标处出现后固定。
`settings`：普通可缩放窗口、任务栏可见、记住尺寸，左侧固定侧边栏。

### A-004 · 开发环境 — locked
Linux 上做 Vite/浏览器 UI 预览；Windows 24H2 上做原生集成和手测；CI 用 Windows runner 出包。不能把 Linux 上的构建当成 Windows 行为验证。

### A-005 · 窗口与进程纪律 — locked
launcher 关闭后焦点还给上一个窗口；不抢全屏独占应用的焦点；单实例（第二次启动唤起已有实例）；不创建第二个 app/本地服务器。配置、搜索、启动、图标全部在 Rust 侧收口。

### A-006 · 渲染与主题边界 — locked
v1 两套**内置布局**（Ring / List）+ **token 主题**（CSS 变量）。不做第三方布局代码、不做远程脚本、不做 eval。未来的 token 包必须是数据，不是代码。

---

## 3. 触发与安全

### T-001 · 默认热键 — locked
- **裸 Win 单击** → 主环；
- **Win+S** → Search；
- **Alt+Space** → 主环兜底（永远可用）；
- 两个 Win 触发器**独立开关**，默认开；关掉就不装对应钩子。

### T-002 · HotKeys 页 — locked
全局热键全部在 OrbitHub Settings → HotKeys 统一管理。动作：打开主环 / 打开 Search / 切换 Ring-List / 打开 OrbitHub Settings / 暂停恢复 Win 接管。每个动作一个普通组合（`RegisterHotKey`）；**系统触发器只有 Win 单击、Win+S**，可关不可改成别的裸键。冲突检测 + 重置默认。环内 1–6/方向/Enter/Esc 固定，不在此页。

### T-003 · 钩子安全 — locked
钩子独立线程，回调只入队，不做 UI/IO/磁盘/网络。启动写 `session.lock`；异常退出后本次启动**自动停用 Win 接管**，托盘 toast + “重新启用/查看日志”；启动按住 Esc 跳过接管；连续两次异常保持停用，直到手动开。

### T-004 · 全屏与焦点 — locked
全屏独占应用前台时默认不弹（可配白名单）；关闭/失焦/Esc/点环外关闭；点环外吞掉这次点击；v1 不做逐像素穿透；关闭后焦点还给上一个窗口。

### T-005 · 提权模型 — locked
启动器自身永远非提权。管理员项每次走 `ShellExecuteEx` `runas`，**不做计划任务/服务静默提权**；UAC 关闭时可自然不弹，但代码路径按 UAC 开启设计。

### T-006 · 已知限制 — locked
Win+L、Ctrl+Alt+Del、UAC 安全桌面不可接管；游戏反作弊、提权窗口前台、远程桌面、IME 切换是边缘案例。文档记录，不承诺全兼容。裸 Win 只做“轻量路由 + 未分配 VK 屏蔽 Start”，不吞掉所有 Win 组合再回放。

### T-007 · 托盘 — locked
托盘只有四项：显示启动器 / OrbitHub 设置 / 暂停-恢复 Win 接管 / 退出。主题、语言、自启不在托盘重复。

---

## 4. 交互与视觉

### U-001 · 六胶囊 — locked
Files / Websites / Applications / Terminal / Search / Settings。**名称、图标可改；顺序、数量锁死**。schema 仍按数组渲染，为 v0.2 顶层自定义留缝。Settings 是二级星环，不是直接动作。

### U-002 · Settings 子环 — locked
两个固定系统项：**WinSys Settings**（`ms-settings:`）和 **OrbitHub Settings**（打开设置窗口）。系统项固定，不进入条目编辑器。

### U-003 · 星环交互 — locked
主环**静态六格**；hover 只高亮，单击进入子环/执行叶子；数字键 1–6 直达；子环 >8 项才启用滚轮旋转；Backspace/Esc/右键返回；Esc/点外部关闭；打字即搜。**拖拽甩出 v0.2**。

### U-004 · 出现位置 — locked
以**光标为圆心**出现，之后固定；按光标所在显示器取 DPI；用工作区 clamp；超出边界整体平移，仍放不下缩到 0.85；原地 scale/fade；关闭后焦点归还。

### U-005 · List 主题 — locked
搜索优先 + 空状态六类 chips（Files / Websites / Applications / Terminal / Search / Settings）。点 chip 展示该类条目列表；Search chip 聚焦输入；Settings chip 显示两个系统项。与 Ring 共用同一状态机/搜索/排序。

### U-006 · 搜索浮层 — locked
选中 Search 后，单输入胶囊展开成搜索栏，六胶囊淡出，结果是**列表浮层**（复用 List 组件），分组 **Apps / Files / Websites / Web**。上限 **8 / 8 / 4 / 1**；精确 > 前缀 > 模糊；策展优先于索引。

### U-007 · 搜索动作 — locked
Enter 打开；Shift+Enter 所在文件夹（文件/文件夹/应用）；Ctrl+Enter 管理员启动（应用/终端）；Ctrl+C 复制路径/URL；右键同动作。**v1 无最近使用、搜索历史、pin**；空查询显示六 chips，不显示历史。

### U-008 · Web 行为 — locked
URL 直接打开；否则 Web 行“用 Bing 搜索 …”，默认 Bing，可换 Google / DuckDuckGo / Baidu；默认浏览器。**不自动联网**，只有用户选择 Web 行才打开浏览器。

### U-009 · 动效 — locked
待机胶囊 1.0↔1.015 呼吸（6s，错峰 0.2s），环上一条高光 12s 缓慢绕行；hover 抬升 2px/1.06、图标增亮（140ms）；选中 pill 展开，环偏转 2–3°；子环 20ms stagger；开/关场 0.92→1 弹簧 + 模糊淡入；搜索时环收缩、输入条展开。`prefers-reduced-motion` 退化；隐藏暂停待机；不做持续 360° 旋转。

### U-010 · 背景 — locked
不加全屏遮罩，只给环局部阴影/光晕；不做逐像素穿透；点击环外关闭并吞掉这次点击。

### U-011 · 分类页编辑 — locked
Files / Websites / Applications / Terminal 页负责条目 CRUD、排序、图标、测试；空分类子环提示“去设置里添加”。v1 不做环上拖拽/内联编辑。

### U-012 · 设置页 IA — locked
侧边栏顺序：**General → Files → Websites → Applications → Terminal → Search → HotKeys → Appearance → 项目说明/About**。
- General：Capsules 六类名称/图标、自启、语言、启动行为、便携信息、更新检查（v0.2）。
- Search：provider 卡片/状态/Test/端口/引擎/条数/Explorer 提示与官方链接。
- Appearance：Ring/List、深浅色/跟随系统、强调色、token、reduced motion。
- About：版本、MIT、GitHub、第三方/致谢、日志/诊断、快捷键速查、灵感来源。

### U-013 · 双语 — locked
v1 简体中文 + English，设置页可切换；首次启动跟 Windows 显示语言（zh-* → 中文，其他 → English）；切换即时生效；两份 catalog 完整，缺失 key 回退英文。

### U-014 · 可访问性 — locked
键盘全可达、焦点可见、Esc/Enter/方向键完整；reduced motion；高对比度 token；胶囊/结果 ARIA 标签；屏幕阅读器用户可切 List 主题作为逃生舱。

---

## 5. 数据与配置

### D-001 · 配置位置 — locked
默认配置 `%APPDATA%\OrbitHub\config.json`；缓存/日志/图标 `%LOCALAPPDATA%\OrbitHub`。便携 ZIP 检测 `portable.txt`，使用 `.\data\config`、`.\data\cache`、`.\data\logs`，不写注册表（自启默认关）。`--data-dir` 留给测试/高级用户。

### D-002 · 顶层模型 — locked
JSON 顶层：`schemaVersion`、`settings`、`categories[6]`。六类固定 id：`files`、`websites`、`applications`、`terminal`、`search`、`settings`；`system: true`。Settings 的两个系统项固定；Search 是系统输入，不是普通条目。

### D-003 · Item 类型 — locked
`type = folder | url | app | command | system`。v1 设置页只编辑六类里的**叶子条目**；`group` 类型在 schema 中保留给 v0.2 的嵌套组，v1 不暴露创建入口。

### D-004 · 配置生命周期 — locked
`schemaVersion` + 迁移；原子写（temp + rename）；迁移前备份；热重载；导入/导出；手改 JSON 与 GUI 双轨；校验失败保留上一份 good config，不白屏。

### D-005 · 校验 — locked
路径必须存在；URL 仅 **http/https**；名称非空；重复目标警告不阻断；导入做 schema 校验；错误定位到字段/行。自定义命令/终端项允许可执行路径与参数，但不做字符串拼接启动。

### D-006 · 图标 — locked
应用/文件夹用 `IShellItemImageFactory`（256px）→ `SHGetFileInfo` 兜底；网页默认抓 `<origin>/favicon.ico`（3s 超时、跟随重定向、直连、不走第三方服务，可关闭），失败退字母头像；分类用 Lucide 精选集 + 自定义 PNG/SVG；自定义图标复制到 `%APPDATA%\OrbitHub\icons`；缓存 `%LOCALAPPDATA%\OrbitHub\icons`；懒加载。

### D-007 · 本地数据边界 — locked
配置、图标、日志都是本地文件；无数据库；无遥测；无崩溃上传。日志滚动 7 天/10MB。

---

## 6. 搜索与启动

### S-001 · 应用索引 — locked
开始菜单（用户 + 全局）`.lnk` + UWP `AppsFolder`（AUMID）+ 注册表 `App Paths`。启动全量扫；`notify` 监听开始菜单，2s 防抖增量重扫；UWP/App Paths 启动扫 + 手动“刷新应用索引”。按解析目标/AUMID 去重，用户开始菜单优先；名字含 uninstall/卸载 默认不进索引（可配置）。索引只在内存，图标懒加载。

### S-002 · 文件 provider 优先级 — locked
**Everything → Listary → Explorer**，固定优先级；用户只能启用/禁用，不能拖拽排序。**不自动启动第三方应用**；只提供“启动 Everything”按钮。

### S-003 · 接入方式 — locked
Everything 优先 IPC（失败走 HTTP）；Listary 走本地 HTTP（默认端口 38431，需用户手动开启 API）；Explorer 用 `search-ms:query=<q>&crumb=location:shell%3A%2F%2FMyComputer`（This PC）兜底。**v1 不实现 Windows Search/SystemIndex**。

### S-004 · Provider 诊断 — locked
Search 设置页 provider 卡片显示 **Connected / Not running / API disabled / IPC denied**，带 Test 按钮、Listary 端口、开启说明。无 provider 时 Files 组提示“安装 Everything 获得即时文件搜索”+ 官方链接；已安装任意一个则不提示。Everything 管理员运行导致 IPC 受限时提示 HTTP/降权。

### S-005 · 搜索管线 — locked
本地条目/应用 120ms 防抖，文件 250ms；请求可取消；结果分组与上限见 U-006；文件结果带 provider 徽标；不合并多 provider 结果。

### S-006 · 启动语义 — locked
应用：`.lnk` / `.exe` / UWP AUMID；支持 args/cwd/管理员。文件夹：Explorer 打开。网页：默认浏览器。终端：cmd / PowerShell 5.1 / cmd(admin) / PowerShell(admin)；优先 `wt.exe`，没装 Terminal 用 conhost；cwd 默认 `%USERPROFILE%`；PowerShell 7 作为自定义项，不做默认第五项。

### S-007 · 管理员启动 — locked
每个管理员项单独 UAC；`runas` 失败退 conhost 并 toast；启动器自身非提权。UAC 关闭时不弹，不改变代码路径。

### S-008 · 文件结果动作 — locked
Enter 打开；Shift+Enter 所在文件夹；Ctrl+C 复制路径；右键同动作；不做 pin/最近使用。

---

## 7. 设置与本地化

### G-001 · 唯一设置入口 — locked
OrbitHub Settings 是唯一设置入口；托盘只保留 T-007 四项。所有自定义（六类名称/图标、条目、热键、主题、语言、provider、终端）都在设置页完成。

### G-002 · 条目编辑器 — locked
按类型给字段：folder 路径；url URL + favicon/手动图标；app 目标 + args + cwd + 管理员；command shell + args + cwd + 管理员；system 固定动作。带测试按钮、校验、重复警告。v1 不做拖拽/内联编辑。

### G-003 · 双语实现 — locked
所有用户可见文案走 i18n JSON（`zh-CN` / `en-US`）；六类默认英文标签；设置页/提示/错误全本地化；英文文案 AI 初稿 + 维护者审校。

### G-004 · 主题 token — locked
v1 内置 Dark / Light / System + 强调色；token 覆盖颜色、圆角、阴影、字体、图标风格、动效强度；不安装第三方 token 包（v0.2）。

### G-005 · 诊断页 — locked
About/Diagnostics：版本、构建、provider 状态、日志目录、复制诊断、第三方 notices、快捷键速查。无遥测/上传。

---

## 8. 打包与质量

### Q-001 · 安装包 — locked
**NSIS per-user + 便携 ZIP**，不做 MSI；安装到 `%LOCALAPPDATA%\Programs\OrbitHub`；自启写 HKCU；卸载默认保留 `%APPDATA%\OrbitHub` 配置。

### Q-002 · 签名与更新 — locked
v1 **不签名**，发布 SHA256 + SmartScreen 说明；自动更新 **v0.2**（Tauri updater + GitHub Releases，更新清单单独签名）；v0.1 手动下载。

### Q-003 · CI/发布 — locked
GitHub Actions `windows-latest`：pnpm + Rust stable + 缓存；`cargo test`、`pnpm test`、`pnpm lint`、`tsc --noEmit`；`tauri build` 出 NSIS + 便携 ZIP；tag `v*` 生成 draft release，附 SHA256 + CHANGELOG；SemVer + Keep a Changelog；主干开发。

### Q-004 · 测试 — locked
Rust 单测（配置/索引/ranking/provider 解析）+ Vitest（ranking/i18n）+ 手动 Windows smoke；v1 不做 Playwright E2E。钩子/窗口/提权/IME/多屏必须 Windows 手测。

### Q-005 · 性能预算 — locked
冷启动 <2s；热键到可见 <100ms；空闲内存 <150MB；应用搜索 <30ms；文件首屏 <300ms（Everything 热）；安装包 <30MB。

### Q-006 · 日志 — locked
`%LOCALAPPDATA%\OrbitHub\logs`，滚动 7 天/10MB；无遥测、无崩溃上传；诊断页可复制。

### Q-007 · 许可证/贡献 — locked
MIT；v1 前不收外部 PR；LICENSE 第一天放；README 中英双语；第三方 notices 在 About。

### Q-008 · 文档 — locked
`AGENTS.md`（Windows 大小写不敏感）、`README.md` / `README.zh.md`、`DECISIONS.md`、`docs/`、`docx/`（导出文档）、根目录两张交互图；图源在 `docs/diagrams/`，不要手改 HTML。

---

## 9. 维护者接受的小默认

这些没有单独投票，但已包含在共识里；如要改，按 X 条目记录。

- **X-001** x64 首发；arm64 暂不承诺。
- **X-002** 安装器最低 Win11 23H2；主测 24H2/25H2。
- **X-003** 启动默认只驻留托盘；第二次启动唤起主环；`--settings` 打开设置；开启 Win 接管时建议自启，但自启仍可选。
- **X-004** URL 仅 http/https；其他 scheme 进 v0.2。
- **X-005** 空搜索显示六 chips，不显示历史；不自动联网。
- **X-006** v1 内置 Dark/Light/System + 强调色；不装第三方 token 包。
- **X-007** 中文输入法组合期间不触发搜索/回车；Enter 只确认候选。
- **X-008** HotKeys 页只管全局热键；环内 1–6/方向/Enter/Esc 固定。
- **X-009** 应用索引排除 uninstall/卸载（可配）；Steam/Epic 不做。
- **X-010** 当前仓库文档中文优先；公开前补英文。
- **X-011** Search 已打开时再按 Win+S = 聚焦输入，不关闭；Search 中按 Win 回主环（再按关闭）；Search 中 Esc 空查询回主环。

---

## 10. v0.2 backlog（明确不在 v1）

- 自动更新 + 更新签名密钥。
- Windows Search / SystemIndex provider（优先 C# sidecar，避免 Rust COM/OLE DB）。
- 拖拽文件夹/URL 到环上快速添加。
- 最近使用、搜索历史、从结果 pin 到分类。
- Steam / Epic 库索引。
- 用户可安装 token 主题包（只能改 token，不能执行代码）。
- 每项指定浏览器 / 替代文件管理器。
- 顶层胶囊自定义（增删/排序）。
- 嵌套 group 的设置页编辑。
- Playwright E2E。
- arm64 构建与真机验证。
- 触摸/平板手势（与 Android 无关）。

---

## 11. 变更记录

| 日期 | 变更 | 原因 |
|---|---|---|
| 2026-10-25 | v1 决策首次锁定（P/A/T/U/D/S/G/Q/X） | 设计 grill 收敛；两张图通过 showcase 校验 |
| 2026-10-25 | 补充 X-011：Search 内 Win+S 聚焦、Win 回主环 | 状态机补 subring→Search；消除“按实现定”的歧义 |

**改决策的流程：**

1. 在 `DECISIONS.md` 追加一条 dated entry（新 ID 或修订说明）。
2. 写清影响面：文档、图、配置迁移、测试、发布。
3. 更新 `docs/` 对应文档；如涉及架构/状态，重跑 `docs/diagrams/` 的 JSON。
4. 不要删除旧决策；标记 superseded，保留历史。
