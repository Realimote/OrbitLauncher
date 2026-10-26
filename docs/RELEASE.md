# 发布

> 决策：[`../DECISIONS.md`](../DECISIONS.md) · 测试：[`TESTING.md`](TESTING.md)

---

## 1. 版本

- SemVer：`MAJOR.MINOR.PATCH`。
- v0.x 允许 breaking change；每次 breaking 在 CHANGELOG 标注。
- `CHANGELOG.md` 用 Keep a Changelog；`Unreleased` → 版本日期。
- tag：`v0.1.0`、`v0.2.0`。

---

## 2. 产物

| 产物 | 说明 |
|---|---|
| `OrbitHub_<version>_x64-setup.exe` | NSIS 每用户安装，不弹 UAC |
| `OrbitHub_<version>_x64-portable.zip` | 便携；`portable.txt` 检测后写 `.\data` |
| `SHA256SUMS.txt` | 所有产物校验和 |
| `CHANGELOG` 片段 | release notes |

- 安装目录：`%LOCALAPPDATA%\Programs\OrbitHub`。
- 配置：`%APPDATA%\OrbitHub`；缓存/日志：`%LOCALAPPDATA%\OrbitHub`。
- 卸载默认保留配置；文档说明手动删除路径。
- 不做 MSI（v1）。

---

## 3. 签名

- v1 **不签名**；Windows SmartScreen 可能拦截。
- README/Release 页面明确说明，并给 SHA256。
- 未来：Azure Trusted Signing / EV 证书；签名后再考虑自动更新信任链。
- Tauri updater 的更新清单签名（minisign）与 Windows Authenticode 是两件事；v0.2 生成并保管私钥。

---

## 4. 自动更新（v0.2）

- Tauri updater + GitHub Releases。
- 更新清单单独签名；私钥不入库。
- 更新前备份配置；失败回滚。
- 稳定通道 / beta 通道（可选）。
- v0.1 只提供手动下载。

---

## 5. CI 发布

```text
push/tag v*
  → GitHub Actions windows-latest
  → pnpm install / test / lint / tsc
  → cargo fmt/clippy/test
  → tauri build (NSIS + exe)
  → portable zip
  → SHA256SUMS
  → draft release (manual publish)
```

- tag 触发 draft，不自动公开。
- Release notes 从 CHANGELOG 取。
- 上传失败可重跑；不覆盖已发布版本，改为新 patch。

---

## 6. 发布前检查

- [ ] `DECISIONS.md` 范围与实现一致；
- [ ] 手测矩阵通过（`TESTING.md`）；
- [ ] 性能预算达标；
- [ ] 中英文案完整；
- [ ] 安装版/便携版都能启动；
- [ ] 卸载保留配置符合预期；
- [ ] 升级安装不丢配置；
- [ ] 日志/诊断可用；
- [ ] README/截图/CHANGELOG 更新；
- [ ] SHA256 生成；
- [ ] 无 secret/证书/个人路径入库；
- [ ] 第三方 notices 更新。

---

## 7. 回滚

- 保留上一版安装包与 SHA256。
- 配置迁移前备份；新版本启动失败时用户可回退旧版。
- 若配置 schema 升级不可逆，先备份并在 release notes 说明。
- 严重问题：撤回 release（unpublish），发布 patch；不 force-push tag。

---

## 8. 发布后

- 监控 issue（无遥测，靠用户反馈）。
- 收集 Windows build/UAC/Provider 信息。
- 记录已知问题到 `docs/ROADMAP.md` / release notes。
- 不把崩溃上传/遥测偷偷加回来；需要诊断时让用户手动复制。
