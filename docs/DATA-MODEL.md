# 数据模型与配置

> 决策契约：[`../DECISIONS.md`](../DECISIONS.md)
> 相关：[`ARCHITECTURE.md`](ARCHITECTURE.md) · [`UX.md`](UX.md) · [`SEARCH.md`](SEARCH.md)

---

## 1. 文件位置

| 内容 | 默认路径 | 便携模式 |
|---|---|---|
| 配置 | `%APPDATA%\OrbitHub\config.json` | `.\data\config\config.json` |
| 配置备份 | `%APPDATA%\OrbitHub\backups\` | `.\data\config\backups\` |
| 自定义图标 | `%APPDATA%\OrbitHub\icons\` | `.\data\icons\` |
| 图标缓存 | `%LOCALAPPDATA%\OrbitHub\icons\` | `.\data\cache\icons\` |
| 日志 | `%LOCALAPPDATA%\OrbitHub\logs\` | `.\data\logs\` |
| UI 状态 | `%LOCALAPPDATA%\OrbitHub\state.json` | `.\data\cache\state.json` |

- 便携模式：exe 同目录存在 `portable.txt` 即启用；不写注册表，自启默认关。
- `--data-dir <path>` 覆盖根目录（测试/高级用户）。
- 配置是**唯一**用户可手改的来源；UI 状态（窗口尺寸/最后设置页）单独放 `state.json`，不算配置。

---

## 2. 顶层结构

```json
{
  "schemaVersion": 1,
  "settings": {},
  "categories": [
    { "id": "files",        "name": "Files",        "icon": "lucide:folder",     "system": true, "items": [] },
    { "id": "websites",     "name": "Websites",     "icon": "lucide:globe",      "system": true, "items": [] },
    { "id": "applications", "name": "Applications", "icon": "lucide:layout-grid", "system": true, "items": [] },
    { "id": "terminal",     "name": "Terminal",     "icon": "lucide:terminal",   "system": true, "items": [] },
    { "id": "search",       "name": "Search",       "icon": "lucide:search",     "system": true, "items": [] },
    { "id": "settings",     "name": "Settings",     "icon": "lucide:settings",   "system": true, "items": [] }
  ]
}
```

- `schemaVersion`：整数，当前 `1`。
- `categories`：必须正好六项，id 固定，顺序固定；名称/图标可改。
- `search` 和 `settings` 的 `items` 为空；输入框和两个系统动作由后端注入，不能从配置删除。
- 顶层不存 `id`/`name` 之外的 UI 状态；窗口位置不持久化（每次跟随光标）。

---

## 3. Settings

```json
{
  "settings": {
    "language": "system",
    "theme": {
      "layout": "ring",
      "mode": "system",
      "accent": "blue",
      "reducedMotion": "system"
    },
    "takeover": {
      "winTap": true,
      "winS": true
    },
    "hotkeys": {
      "openMainFallback": "Alt+Space",
      "openSearchFallback": null,
      "toggleList": null,
      "openSettings": null,
      "pauseTakeover": null
    },
    "startup": {
      "autostart": false,
      "showOnStart": false
    },
    "search": {
      "provider": "auto",
      "everything": { "enabled": true },
      "listary": { "enabled": true, "port": 38431 },
      "engine": "bing",
      "limits": { "apps": 8, "files": 8, "websites": 4, "web": 1 }
    },
    "terminal": {
      "cwd": "%USERPROFILE%",
      "preferWindowsTerminal": true
    },
    "logging": {
      "level": "info"
    }
  }
}
```

### 3.1 字段说明

| 字段 | 类型/枚举 | 说明 |
|---|---|---|
| `language` | `system` / `zh-CN` / `en-US` | 首次跟系统；设置页可覆盖 |
| `theme.layout` | `ring` / `list` | v1 只允许内置布局 |
| `theme.mode` | `system` / `light` / `dark` | |
| `theme.accent` | 预设 token | `blue` / `violet` / `emerald` / `amber` / `rose` / `slate`（v1 预设） |
| `theme.reducedMotion` | `system` / `reduce` / `allow` | 跟随系统默认 |
| `takeover.winTap` | boolean | 是否接管裸 Win |
| `takeover.winS` | boolean | 是否接管 Win+S |
| `hotkeys.openMainFallback` | combo / null | 主环兜底；默认 `Alt+Space`；不允许裸键 |
| `hotkeys.openSearchFallback` | combo / null | Search 的普通组合；默认 null（Win+S 是系统触发器） |
| `hotkeys.toggleList` | combo / null | 切换 Ring/List |
| `hotkeys.openSettings` | combo / null | 打开设置 |
| `hotkeys.pauseTakeover` | combo / null | 暂停/恢复 Win 接管 |
| `startup.autostart` | boolean | 写 HKCU Run；便携模式默认关 |
| `startup.showOnStart` | boolean | 启动时是否显示主环；默认 false |
| `search.provider` | `auto` / `everything` / `listary` / `explorer` | `auto` 按固定优先级 |
| `search.everything.enabled` | boolean | 用户可禁用 |
| `search.listary.enabled` | boolean | |
| `search.listary.port` | 1–65535 | 默认 38431 |
| `search.engine` | `bing` / `google` / `duckduckgo` / `baidu` | Web 行默认引擎 |
| `search.limits` | 正整数 | v1 默认 8/8/4/1；可限制在 1–12/1–12/1–8/1 |
| `terminal.cwd` | 路径/环境变量 | 默认 `%USERPROFILE%` |
| `terminal.preferWindowsTerminal` | boolean | 没装则自动 conhost |
| `logging.level` | `error` / `warn` / `info` / `debug` | 默认 `info` |

### 3.2 Combo 语法

- 规范形式：`Alt+Space`、`Ctrl+Shift+K`、`F9`。
- 修饰键：`Ctrl` / `Alt` / `Shift`；v1 兜底组合不使用裸 Win（Win+key 保留给系统触发器）。
- 不允许裸字母/裸数字作为全局热键。
- 冲突：注册失败或与另一动作重复时，设置页 inline 报错，不静默覆盖。

---

## 4. Category

```json
{
  "id": "files",
  "name": "Files",
  "icon": "lucide:folder",
  "system": true,
  "items": []
}
```

| 字段 | 说明 |
|---|---|
| `id` | 固定六值之一 |
| `name` | 显示名；用户可改；默认英文 |
| `icon` | `lucide:<name>` / `asset:<id>` |
| `system` | 恒为 `true`；v1 不开放增删 |
| `items` | 该分类的条目；search/settings 为空 |

- 顺序 = 数组顺序；v1 不允许拖拽排序。
- `settings` 的两个系统动作不在这里；由后端固定注入。
- `search` 的输入框不由 items 表示。

---

## 5. Item

### 5.1 公共字段

```json
{
  "id": "6f1c2a6e-7a3b-4c5d-9e10-2b3c4d5e6f70",
  "type": "folder",
  "name": "Projects",
  "icon": { "kind": "auto" },
  "keywords": ["code", "work"],
  "enabled": true
}
```

| 字段 | 必填 | 说明 |
|---|---|---|
| `id` | 是 | UUID；稳定，不随改名变化 |
| `type` | 是 | `folder` / `url` / `app` / `command` / `system` |
| `name` | 是 | 显示名，非空 |
| `icon` | 否 | 缺省 `auto`；见 §6 |
| `keywords` | 否 | 额外搜索关键词 |
| `enabled` | 否 | 默认 true；false 时不显示/不索引 |
| `subtitle` | 否 | 可选副标题；默认由目标生成 |

### 5.2 folder

```json
{
  "type": "folder",
  "path": "D:/Projects",
  "openInNewWindow": false
}
```

- `path` 必须是绝对路径；`%USERPROFILE%` 等少量环境变量可展开。
- v1 用 Explorer 打开；替代文件管理器 v0.2。
- `openInNewWindow` 可选，默认 false。

### 5.3 url

```json
{
  "type": "url",
  "url": "https://github.com",
  "icon": { "kind": "auto" }
}
```

- 仅 `http` / `https`。
- `icon.kind=auto` → favicon；可改 `asset:<id>`。
- 默认浏览器打开；每项指定浏览器 v0.2。

### 5.4 app

```json
{
  "type": "app",
  "target": "C:/Program Files/Example/Example.exe",
  "args": ["--new-window"],
  "cwd": "C:/Users/me",
  "runAsAdmin": false,
  "source": "manual",
  "aumid": null
}
```

- `target`：exe/lnk 路径，或 UWP 的 `aumid`。
- `args`：字符串数组；不拼 shell 字符串。
- `cwd`：可选；默认 `%USERPROFILE%`。
- `runAsAdmin`：每次 UAC。
- `source`：`manual`（手加）或 `imported`（开始菜单导入）；索引项不写进配置，除非用户 pin/导入。
- UWP 用 `aumid`，由应用索引/AppsFolder 提供；`target` 可为空。

### 5.5 command（终端）

```json
{
  "type": "command",
  "shell": "powershell",
  "args": [],
  "cwd": "%USERPROFILE%",
  "runAsAdmin": false
}
```

- `shell`：`cmd` / `powershell` / `pwsh`；v1 四默认项 = cmd / powershell / cmd(admin) / powershell(admin)。
- `pwsh` 仅当安装时可选；不是默认第五项。
- `args`：字符串数组。
- `cwd`：默认 `%USERPROFILE%`；管理员启动时也要传递。
- `runAsAdmin`：每次 UAC。

### 5.6 system

```json
{
  "type": "system",
  "action": "win-settings",
  "name": "WinSys Settings"
}
```

- `action`：`win-settings`（`ms-settings:`）/ `orbithub-settings`（打开设置窗口）。
- 仅 Settings 子环使用；由后端注入，配置不持久化；不可编辑/删除。

### 5.7 保留类型

`group` 在 schema 中保留给 v0.2 的嵌套组；v1 设置页不暴露创建入口，ring 只渲染两级。若手写配置出现 `group`，v1 读取时忽略并给校验警告，不崩溃。

---

## 6. 图标引用

```json
{ "kind": "auto" }
{ "kind": "lucide", "name": "folder" }
{ "kind": "asset", "id": "a1b2c3d4" }
```

| kind | 行为 |
|---|---|
| `auto` | folder/app → Shell 图标；url → favicon；command → `lucide:terminal`；system → 内置 |
| `lucide` | Lucide 图标名；用于分类/终端/系统 |
| `asset` | `%APPDATA%\OrbitHub\icons\<id>.png`（或便携 `.\data\icons`）；添加时复制，保证可迁移 |

- 分类图标只用 `lucide` / `asset`。
- favicon 抓取：`<origin>/favicon.ico`，3s 超时，跟随重定向，直连；失败字母头像；可关闭。
- 缓存 key：目标路径/URL + mtime/hash；清理 orphan。

---

## 7. 校验

保存/导入时：

- `schemaVersion` 支持；未来版本拒绝并保留文件。
- 六类 id 恰好一次，顺序固定；名称非空；图标引用合法。
- Item id 唯一；type 合法；名称非空。
- folder：绝对路径；存在性在保存时警告、启动时确认。
- url：http/https；URL 解析失败报错。
- app：`target` 或 `aumid` 至少一个；exe/lnk 存在性警告；args 全是字符串。
- command：shell 枚举；cwd 可展开；pwsh 未安装时警告。
- system：只允许两个 action；只读。
- 重复目标：警告，不阻断。
- 图标 asset：存在、在 icons 目录内、无路径穿越。
- 错误定位到字段路径（如 `categories[0].items[2].url`），设置页 inline 显示。

**失败策略：** 保留上一份 good config；不覆盖；弹 toast；设置页显示错误。手改坏 JSON 不应白屏。

---

## 8. 生命周期

```text
load config.json
  → parse JSON
  → schemaVersion? migrate (backup first)
  → validate
  → last-good? use; else defaults + error
  → watch file (debounce 300ms)
  → on change: parse/validate → swap or keep last good
```

- 写入：临时文件 + rename；写前备份当前 good（最多保留 10 份）。
- 导入：schema 校验 + 迁移 + 冲突提示（覆盖/合并）；导入前备份。
- 导出：当前配置 + `schemaVersion`；可选包含自定义图标？
  - v1 导出 JSON；图标不打包，跨机需手动复制（v0.2 再考虑 zip）。
- 迁移：逐版本函数；不可逆迁移要备份。

---

## 9. 环境变量与路径

- 支持展开：`%USERPROFILE%`、`%APPDATA%`、`%LOCALAPPDATA%`、`%PROGRAMFILES%`、`%PROGRAMFILES(X86)%`、`%WINDIR%`、`%TEMP%`。
- 其他变量原样保留，不递归展开。
- 路径统一存正斜杠或反斜杠都接受；写入时保留用户输入。
- 不允许 `..` 逃出 icons/cache 目录。

---

## 10. 完整示例

```json
{
  "schemaVersion": 1,
  "settings": {
    "language": "system",
    "theme": { "layout": "ring", "mode": "system", "accent": "blue", "reducedMotion": "system" },
    "takeover": { "winTap": true, "winS": true },
    "hotkeys": { "openMainFallback": "Alt+Space", "openSearchFallback": null, "toggleList": null, "openSettings": null, "pauseTakeover": null },
    "startup": { "autostart": true, "showOnStart": false },
    "search": {
      "provider": "auto",
      "everything": { "enabled": true },
      "listary": { "enabled": true, "port": 38431 },
      "engine": "bing",
      "limits": { "apps": 8, "files": 8, "websites": 4, "web": 1 }
    },
    "terminal": { "cwd": "%USERPROFILE%", "preferWindowsTerminal": true },
    "logging": { "level": "info" }
  },
  "categories": [
    {
      "id": "files",
      "name": "Files",
      "icon": "lucide:folder",
      "system": true,
      "items": [
        { "id": "11111111-1111-4111-8111-111111111111", "type": "folder", "name": "Projects", "path": "D:/Projects", "icon": { "kind": "auto" }, "keywords": ["code"], "enabled": true }
      ]
    },
    {
      "id": "websites",
      "name": "Websites",
      "icon": "lucide:globe",
      "system": true,
      "items": [
        { "id": "22222222-2222-4222-8222-222222222222", "type": "url", "name": "GitHub", "url": "https://github.com", "icon": { "kind": "auto" }, "enabled": true }
      ]
    },
    {
      "id": "applications",
      "name": "Applications",
      "icon": "lucide:layout-grid",
      "system": true,
      "items": []
    },
    {
      "id": "terminal",
      "name": "Terminal",
      "icon": "lucide:terminal",
      "system": true,
      "items": [
        { "id": "33333333-3333-4333-8333-333333333333", "type": "command", "name": "PowerShell", "shell": "powershell", "args": [], "cwd": "%USERPROFILE%", "runAsAdmin": false, "icon": { "kind": "lucide", "name": "terminal" }, "enabled": true }
      ]
    },
    { "id": "search", "name": "Search", "icon": "lucide:search", "system": true, "items": [] },
    { "id": "settings", "name": "Settings", "icon": "lucide:settings", "system": true, "items": [] }
  ]
}
```

> 示例只展示结构，不是默认配置。默认配置由脚手架提供，terminal 四胶囊、窗口/索引状态等以实际实现为准。

---

## 11. 安全与边界

- `command`/`app` 可以执行程序；只在用户显式 Enter/点击时执行，搜索/加载不执行。
- 不拼接 shell 字符串；`args` 是数组；终端 shell 是白名单。
- 管理员项每次 UAC；配置不能声明“整个应用提权”。
- 配置导入是数据，不是代码；不加载远程资源。
- 不记录完整命令行到日志（可能含敏感参数）；需要时脱敏。
