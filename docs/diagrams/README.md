# 图源与重生成

这里存放两张图的 **Archify JSON 源文件**。根目录的 HTML 是生成产物，不要手改。

| 源文件 | 产物 | 类型 |
|---|---|---|
| [`orbit-hub-runtime.architecture.json`](orbit-hub-runtime.architecture.json) | [`../../orbit-hub-runtime.html`](../../orbit-hub-runtime.html) | architecture |
| [`orbit-hub-state.lifecycle.json`](orbit-hub-state.lifecycle.json) | [`../../orbit-hub-state.html`](../../orbit-hub-state.html) | lifecycle |

## 重生成

先找到本机安装的 `archify.mjs`（Archify skill/CLI 的 `bin/archify.mjs`），然后：

```bash
ARCHIFY=/path/to/archify.mjs

node "$ARCHIFY" finalize architecture \
  docs/diagrams/orbit-hub-runtime.architecture.json \
  orbit-hub-runtime.html \
  --quality showcase --json

node "$ARCHIFY" finalize lifecycle \
  docs/diagrams/orbit-hub-state.lifecycle.json \
  orbit-hub-state.html \
  --quality showcase --json
```

- `meta.output` 已指向根目录 HTML。
- 生成后检查 `*.finalize.json` 收据与 `validate / deliver / check / browser-check`。
- 可选：`visual-check <html> --out-dir <dir>` 生成截图，再目检 1440×900 与 2048×1320。
- 当前图由 Archify showcase 校验通过；`docs/assets/` 是 README 预览图。

## 编辑规则

- 改语义/节点/连线 → 改 JSON，不直接改 HTML。
- 改完同步 `docs/ARCHITECTURE.md` / `docs/UX.md` / `DECISIONS.md`（如涉及决策）。
- 不把 `.archify/` 工作目录提交；根目录 HTML + 本目录 JSON 是交付物。
- 图是设计说明，不是运行时依赖；应用代码不读取这些 HTML/JSON。

## 已知取舍

- 为了在 1440×900 下完整显示图本体，v1 图未放说明卡片；说明在 `docs/`。
- 查看器底部的“节点索引”是辅助面板，在 900px 高视口下可能位于折叠线以下；图本体不受影响。
