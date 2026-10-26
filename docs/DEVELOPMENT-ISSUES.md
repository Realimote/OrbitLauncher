# 规划问题清单（Design Review）

> 日期：2026-10-26 · 范围：Phase 0 全部文档（`DECISIONS.md`、`docs/*`）
> 状态：**已结案（2026-10-26）**。结论已并入 [`../DECISIONS.md`](../DECISIONS.md) 与对应文档；逐条去向见 §5 结案表。
> §1–§3 是审查时的原始问题与建议（历史记录）；**最终结论以 §5 为准**，两者冲突时以 §5 为准。
> 标注“需 spike 验证”的条目基于 Windows 行为经验判断，尚未实测；spike 结论回填到对应文档。

**优先级：** `P0` 可能决定能否做成 / 需改 locked 决策；`P1` 文档矛盾或定义缺失，脚手架前要定；`P2` 记录即可，可后置。

---

## 1. P0 — 可行性风险

### DI-01 · “点环外关闭并吞掉点击”与窗口设计矛盾
- **涉及：** T-004、U-010、[`ARCHITECTURE.md`](ARCHITECTURE.md) §3.1
- **问题：** launcher 窗口只有环大小、不做全屏 overlay、不做逐像素穿透。窗口外的点击直接落到下层应用，无法“吞掉”；“透明区域点击 = 关闭”只覆盖窗口内的透明部分。
- **建议：** 二选一：(a) 覆盖当前显示器的透明窗口（注意内存/合成开销）；(b) 显示期间挂 `WH_MOUSE_LL` 吞掉第一次外部点击。在窗口 spike 中验证后改 T-004/U-010。

### DI-02 · 前台焦点限制未进 spike 退出标准
- **涉及：** A-005、U-003、[`DEVELOPMENT.md`](DEVELOPMENT.md) §1.2
- **问题：** 后台进程调用 `SetForegroundWindow` 常被系统拒绝。拿不到焦点则打字即搜、1–6、Esc 全部失效；文档同时禁止 Alt 注入等绕法。（需 spike 验证）
- **建议：** 窗口 spike 退出标准加“钩子触发后 launcher 100% 获得键盘焦点”；评估从钩子线程上下文激活、`AllowSetForegroundWindow`、`AttachThreadInput` 等方案，并明确失败时的产品行为。

### DI-03 · 钩子被系统静默移除，无检测
- **涉及：** T-003、[`ARCHITECTURE.md`](ARCHITECTURE.md) §8
- **问题：** 回调超过 `LowLevelHooksTimeout` 时 Windows 会静默摘钩子，进程不崩溃，`session.lock` 不触发（[MS Learn](https://learn.microsoft.com/en-gb/archive/blogs/alejacma/global-hooks-getting-lost-on-windows-7)）。失效模式表中“UI 卡死 → 下次启动安全模式”不成立。
- **建议：** 加钩子存活 watchdog（如定期自检/注入探测）+ 自动重装 + 托盘提示；更新失效模式表。

### DI-04 · 正常关机/注销会被判为崩溃
- **涉及：** T-003
- **问题：** 未定义 `WM_QUERYENDSESSION` / `WM_ENDSESSION` 处理。若关机时 `session.lock` 未清理，每次重启都进入安全模式，“连续两次异常保持停用”会频繁误触。
- **建议：** 明确关机/注销/更新重启路径清理 lock；hook spike 检查清单加“重启后不进入安全模式”。

### DI-05 · “IPC 受限改用 Everything HTTP”有安全隐患
- **涉及：** S-003、S-004、[`SEARCH.md`](SEARCH.md) §4.2/§8
- **问题：** Everything HTTP Server 是文件浏览/下载服务，默认可能绑定所有网卡，引导用户开启等于暴露文件系统到局域网。
- **建议：** 首选引导“安装 Everything Service、客户端非提权运行”；HTTP 仅作次选并提示绑定 `127.0.0.1` + 设置密码。

### DI-06 · Alt+Space 并非“永远可用”
- **涉及：** T-001
- **问题：** Alt+Space 是系统窗口菜单键，也是 PowerToys Run 默认热键，`RegisterHotKey` 可能失败。
- **建议：** 定义注册失败行为：托盘 toast + 设置页提示改键；托盘“显示启动器”作为最终入口写进 T-001。

### DI-07 · 决策锁定早于 spike
- **涉及：** `DECISIONS.md` 整体、[`DEVELOPMENT.md`](DEVELOPMENT.md) §3
- **问题：** “不做全屏 overlay / 不挂鼠标钩子 / 不做焦点 hack”等已 locked，恰是 spike 可能推翻的点；spike 无时间盒，也没有失败后的产品形态（如裸 Win 不稳时是否退化为组合键启动器）。
- **建议：** 相关条目改为 `pending-spike`；每个 spike 加时间盒与 Plan B。

---

## 2. P1 — 矛盾与定义缺失

### DI-08 · 版本术语混乱
- **涉及：** 全部文档
- **问题：** “v1”“v0.1”混用。“v1 不做自动更新”与“自动更新 v0.2”并列，若 v1=1.0 则 v0.2 在 v1 之前，自相矛盾；“v1 前不收 PR”指向不明。
- **建议：** 在 [`GLOSSARY.md`](GLOSSARY.md) 定义：v1 范围 = v0.1 发布范围，或改用“MVP / v0.1”统一称呼。

### DI-09 · `search.provider` 枚举与固定优先级冲突
- **涉及：** S-002、[`DATA-MODEL.md`](DATA-MODEL.md) §3.1
- **问题：** `auto|everything|listary|explorer` 允许手选 provider，与“只能启用/禁用、不能排序”矛盾；Explorer 是显式动作而非结果源，不应在枚举中。
- **建议：** 删除 `search.provider`，仅保留各 provider 的 `enabled`。

### DI-10 · 文档出现 v1 禁止的 “pin”
- **涉及：** P-006、[`DATA-MODEL.md`](DATA-MODEL.md) §5.4
- **问题：** “索引项不写进配置，除非用户 pin/导入”。
- **建议：** 改为“除非用户在设置页导入”。

### DI-11 · `source` 字段三套词汇
- **涉及：** [`DATA-MODEL.md`](DATA-MODEL.md) §5.4、[`SEARCH.md`](SEARCH.md) §3.4、[`ARCHITECTURE.md`](ARCHITECTURE.md) §5.3
- **问题：** `manual|imported`、`curated|indexed`、`curated/app/file/website/web` 混用。
- **建议：** 拆成两个字段：配置项 `origin: manual|imported`；搜索结果 `source: curated|indexed|file|web` + `provider`。

### DI-12 · 图标引用格式不统一
- **涉及：** [`DATA-MODEL.md`](DATA-MODEL.md) §2、§4、§6
- **问题：** 分类用字符串 `"lucide:folder"`，条目用对象 `{ "kind": "lucide" }`。
- **建议：** 统一为对象形式。

### DI-13 · 路径存在性规则冲突
- **涉及：** D-005、[`DATA-MODEL.md`](DATA-MODEL.md) §7
- **问题：** D-005“路径必须存在”vs DATA-MODEL“保存时警告”；网络盘、移动盘、未挂载 VHD 未覆盖。
- **建议：** 统一为“警告不阻断，启动时确认”；补离线盘行为。

### DI-14 · `group` / `system` 类型校验冲突
- **涉及：** D-003、[`DATA-MODEL.md`](DATA-MODEL.md) §5.6–5.7、§7
- **问题：** `group` 应“忽略 + 警告”，但不在 type 枚举里，会被判非法；`system` 声称不持久化，却出现在配置校验规则中。
- **建议：** 校验器将 `group` 视为已知保留类型；配置中出现 `system` 项时丢弃并警告。

### DI-15 · 热重载与 GUI 保存的冲突策略缺失
- **涉及：** D-004、[`DATA-MODEL.md`](DATA-MODEL.md) §8
- **问题：**
  1. 自身写文件触发 watcher，可能回环；
  2. 手改坏 JSON 后 GUI 保存会覆盖手改内容；
  3. 首次启动/无 last good 时 last good 存放位置未定义；
  4. 导入“合并”时 UUID 冲突未定义。
- **建议：** 写入时记录自身 hash 以忽略回声；GUI 保存前若磁盘文件无效，先另存 `config.invalid-<ts>.json`；last good 固定存 `backups/last-good.json`；合并时冲突 UUID 重新生成。

### DI-16 · 排序没有总序
- **涉及：** U-006、[`SEARCH.md`](SEARCH.md) §5.2
- **问题：** “策展优先”与“精确 > 前缀 > 模糊”谁先未定；同一应用既是策展又在索引中时可能重复出现。
- **建议：** 定义排序键（如 `matchTier` → `curated` → 名称长度）；策展项与索引项按目标/AUMID 去重。

### DI-17 · 按键语义冲突
- **涉及：** U-003、U-007、[`UX.md`](UX.md) §3.3、§5.4
- **问题：**
  1. 主环上数字 1–6 是直达，同时“字母/数字输入进入 Search”；
  2. 搜索框内 Ctrl+C 定义为复制结果路径，与复制输入文字冲突。
- **建议：** 主环数字只做直达；Ctrl+C 仅在输入框无选区时复制结果。

### DI-18 · 管理员启动细节
- **涉及：** S-006、S-007
- **问题：**
  1. “runas 失败退 conhost”未区分用户取消 UAC（`ERROR_CANCELLED`，不应降级）与真正失败；
  2. 提权后的 cmd 通常忽略 `lpDirectory`，cwd 需靠参数传入（cmd `/k cd /d`，wt `-d`）。（需 spike 验证）
- **建议：** 取消 UAC = 静默放弃；wt 不可用才降级 conhost；cwd 通过参数传递并加入手测矩阵。

### DI-19 · “不拼 shell 字符串”字面上做不到
- **涉及：** D-005、[`SECURITY.md`](SECURITY.md) §4
- **问题：** Windows `CreateProcess`/`ShellExecuteEx` 只接受命令行字符串。
- **建议：** 规则改为“args 数组按 `CommandLineToArgvW` 规则统一转义；cmd.exe 单独处理元字符；禁止用户输入直接拼接”，并加单测。

### DI-20 · Provider 状态会过期
- **涉及：** S-004、[`SEARCH.md`](SEARCH.md) §8
- **问题：** 状态只在启动/设置页/Test 时更新；Everything 晚于本程序启动时，搜索仍走旧状态。
- **建议：** 每次文件查询时实时探测（带短缓存），失败即降级。

---

## 3. P2 — 记录即可

### DI-21 · 杀软误报风险
未签名 + 全局键盘钩子 + 开机自启，容易被识别为键盘记录器。比 SmartScreen 影响更大。→ 写入 [`RELEASE.md`](RELEASE.md)，发布前提交 Microsoft 误报申诉。

### DI-22 · 性能预算缺测量口径
空闲 <150MB 是否包含 WebView2 子进程；“热键到可见 <100ms”如何计时。→ 在 [`TESTING.md`](TESTING.md) 定义方法；settings 窗口按需创建、关闭即销毁。

### DI-23 · 缺少拼音/首字母匹配
主要用户是中文用户，开始菜单大量本地化名称，没有拼音只能切中文输入法搜索。→ 重新评估是否进 v1。

### DI-24 · favicon 策略命中率低
只抓 `<origin>/favicon.ico`，很多站点不在此处。→ 加解析 HTML `<link rel=icon>`（仍直连）与响应大小上限。

### DI-25 · 双实例/双钩子
便携版与安装版同时运行会挂两个 Win 钩子；单实例是否跨数据目录未定义。→ 单实例锁按用户会话全局，不按数据目录。

### DI-26 · v1 范围偏大
9 个设置页、两套布局、3 个 provider、i18n、便携版、NSIS。→ 定义更小的可用切片（如 Ring + Everything + 基础设置），其余按序追加。

### DI-27 · 文档小问题
- [`DEVELOPMENT.md`](DEVELOPMENT.md) §14 Open Questions 写“暂无”，应链接本文；
- [`../README.zh.md`](../README.zh.md)“为什么再做一个月球？”疑似笔误。

---

## 4. 审查追加（2026-10-26）

以下 5 条不在原清单里，是审查时核对文档与 Windows 事实后发现的；顺延编号 DI-28..DI-32（对应讨论中的 N1..N5）。

### DI-28 · WebView2 让 150MB 预算没有余量
- **涉及：** Q-005、[`TESTING.md`](TESTING.md) §6
- **问题：** Tauri 2 + WebView2 是多进程；只看主进程会低估。150MB 对一个空页面都紧。
- **结论：** 预算改为软目标 + 触发线；口径含 `msedgewebview2` 子进程、p50/p95；>250MB 或冷启动 >3s 强制评估换栈。

### DI-29 · 分类默认名无法区分“默认”与“改名”
- **涉及：** D-002、[`DATA-MODEL.md`](DATA-MODEL.md) §2/§4、[`UX.md`](UX.md) §9
- **问题：** `name` 是字符串，切语言时无法判断该不该重命名。
- **结论：** `name: string | null`；`null` = 本地化默认名；字符串 = 用户改名，不随语言切换。

### DI-30 · 失焦关闭 × 焦点获取失败 = 自隐藏循环
- **涉及：** A-005、T-004、[`ARCHITECTURE.md`](ARCHITECTURE.md) §3
- **问题：** 窗口 show 后从未 activate，deactivate 仍可能触发 hide。
- **结论：** 焦点失败重试一次→不显示 + toast；首次 activate 前忽略 deactivate。

### DI-31 · Everything IPC 不是“本机管道”
- **涉及：** S-003、[`SECURITY.md`](SECURITY.md) §5
- **问题：** Everything IPC 是 `WM_COPYDATA` 打到隐藏窗口；非提权访问提权实例被 UIPI 挡掉。
- **结论：** 文档改正；v1 只走 IPC，引导 Service + 非提权，不做 HTTP。

### DI-32 · “未分配 VK 屏蔽 Start”就是 SendInput 注入
- **涉及：** T-003、T-006、[`SECURITY.md`](SECURITY.md) §2.1
- **问题：** 提权窗口前台时 `SendInput` 可能被 UIPI 静默拒绝，Start 会闪现。
- **结论：** 记为已知限制；hook spike 实测并写进手测矩阵；不额外做提权检测。

---

## 5. 结案表

| ID | 优先级 | 状态 | 处理结论（去向） |
|---|---|---|---|
| DI-01 | P0 | closed | 窗口内透明区吞掉并关闭；窗口外穿透。T-004 / U-010 / ARCH §3.1 |
| DI-02 | P0 | closed | 焦点失败重试一次→不显示 + toast；窗口 spike 退出项 100/100。A-005 / T-004 |
| DI-03 | P0 | closed | 60s 自愈重装 + 解锁/显示/唤醒重装 + 托盘状态。T-003 / ARCH §4.1 |
| DI-04 | P0 | closed | `WM_QUERYENDSESSION`/`WM_ENDSESSION` + clean-exit；lock 记 sessionId/bootTime。T-003 / D-004 |
| DI-05 | P0 | closed | v1 只走 Everything IPC，不做 HTTP；引导 Service + 非提权。S-003 / S-004 / SECURITY §5 |
| DI-06 | P0 | closed | 注册失败 inline + toast + 候选；首次启动冲突检测；托盘兜底。T-001 |
| DI-07 | P0 | closed | 引入 pending-spike + 结案门槛 + baseline commit。新增 Q-009 |
| DI-08 | P1 | closed | v1 ≡ v0.1.0；GLOSSARY 定义；PR 闸门显式。P-002 / Q-007 / GLOSSARY |
| DI-09 | P1 | closed | 删 `search.provider`。DATA-MODEL §3 / S-002 |
| DI-10 | P1 | closed | “pin/导入”改为“设置页导入”。DATA-MODEL §5.4 / SEARCH §3.4 |
| DI-11 | P1 | closed | 配置 `origin`；结果 `kind` + `source` + `provider`。DATA-MODEL §5.4 / ARCH §5.3 / SEARCH §3.4 |
| DI-12 | P1 | closed | 图标统一对象形式。DATA-MODEL §2/§4/§6 |
| DI-13 | P1 | closed | 保存警告、启动确认、离线盘不报错。D-005 / DATA-MODEL §7 |
| DI-14 | P1 | closed | `group` 保留不渲染；`system` 丢弃警告；未知字段 round-trip。D-003 / DATA-MODEL §5.6-5.7 |
| DI-15 | P1 | closed | 回声/坏 JSON 另存/last-good/合并 UUID/冲突横幅。D-004 / DATA-MODEL §8 |
| DI-16 | P1 | closed | 排序键 + 去重。SEARCH §5.2 / ARCH §4.3 |
| DI-17 | P1 | closed | 1–6 只直达；`Ctrl+C` 原生；`Ctrl+Shift+C` 复制路径。U-007 / UX §5.4 / SEARCH §6 |
| DI-18 | P1 | closed | `ERROR_CANCELLED` 静默；cwd 机制留 spike；失败记已知限制。S-006 / S-007 |
| DI-19 | P1 | closed | `CommandLineBuilder` + 转义单测。D-005 / SECURITY §4 |
| DI-20 | P1 | closed | 实时探测 + 30s/5s 缓存 + 30s 退避。S-004 / SEARCH §8 |
| DI-21 | P2 | closed | 发布清单 + Microsoft 误报申诉；不阻塞开发。RELEASE §3.1 |
| DI-22 | P2 | closed | 口径含 WebView2 子进程；hook→首帧 rAF；p50/p95。TESTING §6 |
| DI-23 | P2 | closed | 首字母进 v0.1；全拼 v0.2。X-012 / SEARCH §5.2 |
| DI-24 | P2 | closed | `<link>` 进 v0.2；v0.1 只做 `/favicon.ico`。D-006 |
| DI-25 | P2 | closed | 会话级全局单实例 + 命名管道。X-013 / D-004 |
| DI-26 | P2 | closed | v0.1.0 收窄为 Ring 切片；List 等进 v0.2。P-005 / U-005 |
| DI-27 | P2 | closed | DEVELOPMENT §14 链本文；README.zh 标题改“启动器”。执行项 |
| DI-28 | P0 | closed | 性能改软目标 + 触发线；口径含子进程与 p95。Q-005 / TESTING §6 |
| DI-29 | P1 | closed | `name: string \| null`；null = 本地化默认。D-002 / DATA-MODEL §2/§4 |
| DI-30 | P1 | closed | 无焦点不显示；首次 activate 前忽略 deactivate。A-005 / T-004 |
| DI-31 | P2 | closed | SECURITY §5 改为 `WM_COPYDATA` + UIPI。SECURITY §5 |
| DI-32 | P2 | closed | T-006 已知限制；spike 实测提权前台 Start 闪现。T-006 / TESTING §5.1 |

> 所有结论已写入 `DECISIONS.md` 的 2026-10-26 变更记录。未决项：无。spike 相关条目（DI-02/03/18/32）的实测结果在 Phase 1 回填。
