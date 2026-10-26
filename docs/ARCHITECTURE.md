# 运行时架构

> 对应图：[`../orbit-hub-runtime.html`](../orbit-hub-runtime.html)
> 决策契约：[`../DECISIONS.md`](../DECISIONS.md)
> 状态机：[`../orbit-hub-state.html`](../orbit-hub-state.html)

---

## 1. 目标与约束

Orbit Hub 是一个 Windows 11 启动器，核心约束：

- **快**：热键到可见 <100ms（常驻），搜索主路径无阻塞。
- **不打扰**：非提权、无遥测、无后台联网、不自动启动第三方。
- **安全**：全局键盘钩子必须可回退；管理员动作显式 UAC。
- **可维护**：前端不碰 Win32；所有平台能力在 Rust 侧收口。
- **可迭代**：Ring/List 两套渲染器共享一个后端；主题只换 token/布局。

---

## 2. 进程与线程模型

**一个非提权 Tauri 进程。**

```text
┌──────────────────────────── OrbitHub.exe (non-elevated) ───────────────────────────┐
│                                                                                    │
│  WebView2 / React UI                     Tauri async runtime (Rust)               │
│  ├─ launcher window (Ring/List)          ├─ command handlers                       │
│  └─ settings window                      ├─ search orchestration                   │
│                                          ├─ catalog / providers                    │
│                                          ├─ config / icons / logs                  │
│                                          └─ tray & single-instance                 │
│                                                                                    │
│  Hook thread (Win32 message loop)                                                  │
│  └─ WH_KEYBOARD_LL → classify → enqueue (never block) → coordinator                 │
│                                                                                    │
└────────────────────────────────────────────────────────────────────────────────────┘
```

- **UI thread**：WebView2 + React。不做磁盘/网络/COM 阻塞调用。
- **Tauri runtime**：命令、搜索、provider、配置、图标。异步/线程池。
- **Hook thread**：独立的 Win32 消息循环；回调只做键位分类和入队。绝不调用 UI、配置、磁盘、网络。
- **Coordinator**：接收钩子事件，决定 show/hide/back/search；设置窗口位置后再显示，避免闪烁。
- **Tray / single-instance**：系统托盘、第二次启动唤起已有实例。

> 线程划分是设计约束。实现时可以用 Tauri 的 runtime/channel，但“钩子回调不阻塞”是硬要求。

---

## 3. 窗口

### 3.1 launcher

- 透明、无边框、置顶、不占任务栏、不可缩放、默认隐藏。
- 尺寸按星环/子环/结果浮层的最大边界 + 安全 margin；不追求全屏 overlay。
- 出现：读取光标位置 → 选显示器 → 工作区 clamp → 设置窗口位置 → show → 前端入场动画。
- 出现后**固定**；不持续跟随鼠标。
- 关闭：Esc / 再按 Win / 点环外 / 失焦；关闭后把焦点还给之前的窗口。
- 全屏独占应用前台时默认不弹（可配白名单）。
- v1 **不做逐像素穿透**；透明区域的点击由前端处理为“关闭”。

### 3.2 settings

- 普通可缩放窗口，任务栏可见，记住尺寸/位置。
- 左侧固定侧边栏：General / Files / Websites / Applications / Terminal / Search / HotKeys / Appearance / 关于。
- 与 launcher 共享前端 bundle、i18n、主题 token，但独立窗口实例。

### 3.3 焦点归还

显示前记录前台 HWND；关闭时尝试恢复。若前台已变化/已销毁，忽略失败并记录 debug 日志。不要为了抢焦点做全局 Alt 注入等 hack；如必须，单独 spike 评估。

---

## 4. 模块

| 模块 | 职责 | 关键约束 |
|---|---|---|
| `platform::hotkey` | 裸 Win/Win+S 分类、组合键放行、Start mask、安全模式、session lock | 回调只入队；独立线程；可一键停用 |
| `platform::launch` | `ShellExecuteEx`、`runas`、`wt.exe`/conhost、`ms-settings:`、默认浏览器、UWP | 不拼 shell 字符串；每次 UAC；失败 toast |
| `platform::shell` | Start Menu/UWP/App Paths 扫描、文件选择器、Shell 图标 | COM 调用集中在平台层 |
| `catalog` | 应用索引、去重、watcher、排除 uninstall | 内存索引；图标懒加载 |
| `search` | 查询编排、provider、排序、取消、结果上限 | 本地/文件不同防抖；不合并 provider |
| `config` | 读取/校验/迁移/原子写/热重载/备份 | 失败保留 last good；`schemaVersion` |
| `icons` | Shell 图标、favicon、字母头像、缓存 | 3s 超时；可关闭 favicon；无第三方服务 |
| `state` | 托盘、单实例、session lock、诊断 | 无遥测；本地日志 |
| `commands` | 类型化 IPC | 前端唯一入口；`tauri-specta` 生成类型 |

### 4.1 钩子路由（关键）

目标：裸 Win 单击开主环，Win+S 开 Search，其他 Win 组合正常。

设计要点：

1. 记录 Win down 时间、是否发生组合键、是否已触发。
2. 组合键（Win+E/L/Tab/...）一律放行；不拦截、不回放。
3. 触发裸 Win 时，在 Win up 前注入一个未分配 VK 屏蔽 Start；触发后吞掉本次触发键。
4. Win+S 触发时吞掉 S，并同样屏蔽 Start。
5. 钩子回调只写 channel；coordinator 处理 show/hide。
6. 任何异常/超时/退出：OS 自动脱钩；`session.lock` 让下次启动进入安全模式。
7. 启动按住 Esc：本次不装钩子。
8. 连续两次异常退出：保持停用，直到用户手动开。

> 不追求“吞掉所有 Win 组合再回放”。那是更高的风险面，v1 不做。

### 4.2 启动服务

- 应用：`.lnk` / `.exe` / UWP AUMID；args/cwd；管理员 `runas`。
- 文件夹：Explorer 打开。
- URL：默认浏览器；仅 http/https（v1）。
- 终端：`wt.exe cmd.exe` / `wt.exe powershell.exe`；无 Terminal 时 conhost；管理员 `runas`；cwd 默认 `%USERPROFILE%`。
- 失败：toast + 日志；不静默失败。

### 4.3 搜索

- 本地条目/应用：120ms 防抖；文件：250ms。
- 请求带 query id；新请求取消旧请求。
- 结果：Apps / Files / Websites / Web；上限 8/8/4/1。
- 排序：精确 > 前缀 > 模糊；策展优先。
- Provider：Everything → Listary → Explorer；同一时间一个活动 provider；文件结果带徽标。
- 详情见 [`SEARCH.md`](SEARCH.md)。

---

## 5. IPC 契约（草案）

> 名称可在脚手架阶段调整；原则是**类型化、最小面、前端不碰 Win32**。

### 5.1 Commands

| Command | 作用 |
|---|---|
| `get_config` | 返回完整配置 + 校验状态 |
| `save_config` | 校验、原子写、广播 `config-changed` |
| `reload_config` | 手动热重载 |
| `search` | 统一搜索入口（query id、scope） |
| `launch_item` | 按 item id / 结果 id 启动 |
| `open_settings` | 显示/聚焦设置窗口 |
| `open_windows_settings` | `ms-settings:` |
| `get_provider_status` | provider 卡片状态 |
| `test_provider` | 测试连接 |
| `refresh_app_index` | 手动刷新应用索引 |
| `pick_folder` / `pick_file` | 设置页选择器 |
| `fetch_favicon` | 添加/刷新网站图标 |
| `get_diagnostics` | 版本、provider、日志目录 |
| `quit` | 退出 |

### 5.2 Events

`config-changed`、`provider-status-changed`、`show-launcher`、`hide-launcher`、`search-results`、`toast`。

### 5.3 原则

- 所有请求/响应有类型；用 `tauri-specta` 生成 TS。
- 前端不读写 config 文件；只通过命令。
- 搜索结果带 `source`（curated/app/file/website/web）和 `provider`。
- 错误返回结构化 code + message；前端只做展示，不猜原因。

---

## 6. 数据流

### 6.1 打开主环

```text
LL hook (Win up, no combo)
  → channel
  → coordinator: read cursor, pick monitor, clamp, set position
  → show launcher
  → frontend: main ring state
  → focus input? no; ring hover/click
```

### 6.2 搜索

```text
Win+S / click Search / type
  → frontend: search mode
  → invoke search(queryId, query)
  → core: local matches + app index + provider
  → search-results event
  → frontend: grouped list
```

### 6.3 启动

```text
Enter/click result
  → invoke launch_item(resultId)
  → core: resolve item / target
  → platform::launch: ShellExecuteEx (runas if needed)
  → hide launcher + restore focus
  → toast on failure
```

### 6.4 配置

```text
settings UI edit
  → save_config
  → validate → backup → atomic write → config-changed
  → launcher reloads menus/hotkeys/theme
```

---

## 7. 信任边界与安全

- **进程边界**：Orbit Hub 进程非提权；管理员动作通过 `runas` 弹 UAC。进程内没有“提权模式”。
- **前端边界**：WebView2 只加载本地打包资源；不加载远程页面；不执行用户提供的 HTML/JS。
- **配置边界**：配置是用户数据，但 `command`/`app` 条目可以执行程序。只在用户显式点击/回车时执行；不在加载/搜索时执行。
- **Provider 边界**：Everything/Listary 是本机第三方；只读取搜索结果；不自动启动；失败降级。
- **网络边界**：无后台请求；favicon 在添加/刷新时直连站点；Web 只在用户选择 Web 行时开浏览器。
- **主题边界**：v1 只内置布局 + token；第三方 token 包不能执行代码。

详见 [`SECURITY.md`](SECURITY.md)。

---

## 8. 失效模式

| 失效 | 行为 |
|---|---|
| 钩子线程崩溃 | OS 脱钩；写日志；下次启动 `session.lock` → 安全模式 |
| UI 卡死 | 钩子仍只入队；Windows 可能移除钩子；下次启动安全模式 |
| launcher 显示失败 | 记录日志 + toast；Alt+Space 仍可用（若未走同一路径） |
| provider 不可用 | 状态卡片 + Files 组提示；仍可用其他 provider/Explorer |
| 配置校验失败 | 保留 last good；设置页显示错误；不白屏 |
| 图标提取失败 | 占位图标；不阻塞列表 |
| favicon 超时/404 | 字母头像；可手动换图 |
| WebView2 缺失 | 安装器引导安装（Win11 通常自带） |
| Explorer 重启 | 托盘/单实例不受影响；不崩溃 |
| 全屏/提权窗口 | 按策略抑制或显示；记录已知限制 |

---

## 9. 性能预算

| 指标 | 预算 |
|---|---|
| 冷启动 | <2s |
| 热键到可见（常驻） | <100ms |
| 空闲内存 | <150MB |
| 应用搜索 | <30ms |
| 文件首屏（Everything 热） | <300ms |
| 安装包 | <30MB |
| 配置加载 | <50ms |

实现注意：图标懒加载、列表虚拟化（若需要）、搜索取消、避免在 UI 线程做 COM/磁盘、待机动画在隐藏时暂停。

---

## 10. 计划目录

```text
src/                     React + TS
  app/                   window entry, routing
  launcher/              ring + list
  search/                search overlay/results
  settings/              settings pages
  theme/                 tokens + layouts
  i18n/
src-tauri/
  src/main.rs
  src/commands/
  src/platform/hotkey.rs
  src/platform/launch.rs
  src/platform/shell.rs
  src/platform/icons.rs
  src/search/
  src/catalog/
  src/config/
  src/state/
```

目录在脚手架阶段创建；本文只锁定边界，不锁定文件名。

---

## 11. 主要风险

1. **Win 钩子边缘行为**（游戏/反作弊/提权/RDP/IME）。→ Phase 1 spike + 安全模式 + 文档。
2. **Tauri/WebView2 透明窗与焦点**。→ Phase 1 spike；必要时用 Win32 调整。
3. **Listary 7 API 实际返回**。→ 安装实测；不足则降级 Everything/Explorer。
4. **Everything IPC ACL**（管理员运行时）。→ HTTP 兜底 + 诊断。
5. **内存/启动**。→ 早测；避免大依赖；图标懒加载。
6. **设置页范围过大**。→ 先做六类 CRUD + hotkeys + provider；外观 token 后置。

---

## 12. 非目标（v1）

Windows Search、双进程/本地 HTTP、插件系统、第三方布局代码、自动更新、Android、触摸手势、云同步、遥测。
