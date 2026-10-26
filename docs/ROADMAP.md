# 路线图

> 决策以 [`../DECISIONS.md`](../DECISIONS.md) 为准。本文只排顺序和验收，不改范围。

## 总览

| 阶段 | 目标 | 状态 |
|---|---|---|
| Phase 0 | 产品/架构/交互设计、决策清单、两张图 | ✅ 完成（2026-10-25） |
| Phase 1 | 三个技术 spike：钩子、透明窗、provider/图标 | ⏳ 下一步 |
| Phase 2 | Tauri/React 脚手架、CI、配置、i18n、托盘 | 计划 |
| Phase 3 | v0.1 功能（六胶囊、搜索、设置、终端） | 计划 |
| Phase 4 | 加固、性能、安装包、手测矩阵 | 计划 |
| v0.2 | 自动更新、Windows Search、拖拽、recents/pin 等 | backlog |
| Android | 独立仓库/技术栈 | 未来 |

---

## Phase 1 — 技术 spike

**目的：** 用最小代码验证“能不能做”，允许丢弃，不追求产品化。

### 1.1 Win 钩子

- 裸 Win 单击 / Win+S；
- 组合键放行，不卡 Win；
- 未分配 VK 屏蔽 Start；
- IME、全屏、提权窗口、RDP、锁屏；
- `session.lock` + 安全模式 + Esc 跳过。

**退出：** 连续 100 次触发无卡键；常用 Win 组合正常；异常退出后下次启动停用接管。

### 1.2 Tauri 窗口

- 透明/无边框/置顶/不占任务栏；
- 光标圆心 + 工作区 clamp；
- 多屏/每屏 DPI；
- 焦点归还；
- 点外关闭；
- settings 普通窗口；
- 内存/显示延迟初测。

**退出：** 1440p/4K、100/150/200% DPI 位置正确；无闪烁；焦点稳定。

### 1.3 Provider / 图标

- Everything IPC → HTTP；
- Listary HTTP（38431）；
- Explorer `search-ms:`；
- provider 状态检测；
- Shell 图标（exe/lnk/UWP/folder）；
- favicon/字母头像/缓存。

**退出：** 成功/失败路径都能在设置页显示；图标无布局跳动。

---

## Phase 2 — 脚手架

- Tauri 2 + React/TS/Vite/Tailwind/Motion/Zustand；
- `tauri-specta` 类型化 IPC；
- 配置读写/校验/迁移/热重载；
- i18n（zh-CN / en-US）；
- 主题 token + Ring/List 空壳；
- 托盘、单实例、`session.lock`、日志；
- GitHub Actions（Windows）+ 测试骨架。

**退出：** 空壳可启动；热键能显示一个占位窗口；CI 绿；配置可读写。

---

## Phase 3 — v0.1 功能

按依赖顺序，不按“看起来酷”排序：

1. 六胶囊 + 主环静态交互 + 1–6；
2. 设置页骨架 + 六类条目 CRUD + 校验；
3. 应用索引（Start Menu / UWP / App Paths）；
4. Search 浮层 + Apps/Files/Websites/Web + 动作；
5. Everything/Listary/Explorer provider + 诊断；
6. 四终端胶囊 + `wt.exe`/conhost + 管理员；
7. 图标/favicon + 缓存；
8. List 主题 + 六 chips；
9. 双语 + 主题 token（Dark/Light/System + accent）；
10. 便携模式 + NSIS 安装包；
11. 手测矩阵 + 性能收口。

**v0.1 验收：**

- 裸 Win/Win+S/Alt+Space 可用；
- 六个胶囊内容可编辑，重启保留；
- 搜索能出应用/文件/网页，动作正确；
- 终端四项可用（普通/管理员）；
- 设置页中英切换即时生效；
- 安装版/便携版都能启动；
- 性能预算达标；
- 无 P0 bug；手测矩阵通过。

---

## Phase 4 — 加固

- 冷启动/热键延迟/内存/搜索延迟达标；
- 键盘全可达、焦点可见、reduced motion、高对比度；
- 崩溃恢复、日志/诊断；
- 安装包/便携/卸载保留配置；
- README/截图/文档更新；
- 发布 v0.1.0。

---

## v0.2 — backlog

- 自动更新 + 更新签名；
- Windows Search / SystemIndex sidecar；
- 拖拽文件夹/URL 到环上；
- 最近使用、搜索历史、pin；
- Steam/Epic 索引；
- token 主题包（只改 token）；
- 每项指定浏览器 / 替代文件管理器；
- 顶层胶囊自定义；
- 嵌套 group 编辑；
- Playwright E2E；
- arm64 构建与真机；
- 触摸/平板手势（与 Android 无关）。

---

## Android（未来）

- 独立仓库、独立技术栈；
- 主要面向平板；
- 共享的只有产品概念/配置语义，不共享 Windows UI；
- 等 Windows v1 稳定后再开，不在本仓库排期。

---

## “Windows 版成熟”怎么定义

v1 发布后，满足以下条件才考虑 Android：

- 维护者自己每天使用，连续 2 周无 P0/P1 事故；
- 安装版/便携版都能稳定启动；
- 钩子安全模式没有出现“Win 键卡死”；
- 搜索/启动主路径没有阻塞性 bug；
- 文档、诊断、issue 模板可用；
- 至少有 3 个外部用户完成安装并反馈。

---

## 明确不做

Android（本仓库）、插件系统、AI/网页搜索、剪贴板历史、窗口切换、云同步、微软商店、触摸手势、第三方布局代码、Windows Search（v1）、Steam/Epic（v1）、拖拽（v1）、recents/pin（v1）、自动更新（v1）。
