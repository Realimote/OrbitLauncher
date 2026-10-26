# AGENTS.md — Orbit Hub

Operating manual for AI coding agents working on Orbit Hub. Read this before you edit anything.

On Windows the filename is case-insensitive: `AGENTS.md` and `agents.md` refer to the same file. The canonical spelling is `AGENTS.md`; do not create a second copy.

---

## 1. Read first

In this order:

1. [`DECISIONS.md`](DECISIONS.md) — locked v1 product decisions.
2. [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — runtime, modules, IPC, trust boundaries.
3. [`docs/UX.md`](docs/UX.md) — six capsules, ring/list, search, settings.
4. [`docs/DATA-MODEL.md`](docs/DATA-MODEL.md) — config schema and validation.
5. [`docs/SEARCH.md`](docs/SEARCH.md) — app index, providers, ranking.
6. [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) — phases, workflow, definition of done.
7. [`README.md`](README.md) / [`README.zh.md`](README.zh.md).

If a task conflicts with a locked decision, **stop and ask**; do not silently redesign.

---

## 2. Project snapshot

- Product: **Orbit Hub (环聚)**, a Windows 11 launcher with a radial ring and a KRunner-style list.
- Status: **design/docs complete; no application code yet.**
- Target: Windows 11 23H2+ (24H2 / 25H2 tested), x64.
- Stack (planned): Tauri 2, React + TypeScript + Vite + Tailwind + Motion + Zustand, `tauri-specta`, Rust backend (`windows`, serde, tokio, notify, reqwest, tracing).
- Packaging (planned): NSIS per-user + portable ZIP, unsigned, SHA256, updater in v0.2.
- License: MIT. **No external PRs before v1.**

There is intentionally no `package.json` or `src-tauri/` at the time of writing. Do not invent build commands that do not exist. Phase 1 spikes come before the scaffold.

---

## 3. Non-negotiable decisions

Do not change these without a new entry in `DECISIONS.md`:

- **Single non-elevated process.** Admin actions go through per-item `ShellExecuteEx` `runas`; never elevate the whole app silently or via a scheduled task.
- **Bare Win / Win+S are hook triggers.** They are toggles, not arbitrary rebindable bare keys. A safe fallback (`Alt+Space`) must always work.
- **Hook callback never blocks.** The low-level keyboard hook runs on its own thread and only enqueues work. It must not touch UI, disk, network, or config.
- **Crash safety.** A session lock detects abnormal exits; Win takeover is disabled for that session and can be re-enabled by the user.
- **Frontend never calls Win32.** All platform work goes through typed Tauri commands/events.
- **Config is JSON with `schemaVersion`.** Validate, keep the last good copy, migrate before loading. No ad-hoc config files.
- **No telemetry, no crash uploads.** Local rolling logs only.
- **No silent network.** Local search never goes to the network. Web search/browser opens only when the user chooses the Web row. Favicons may be fetched only on add/refresh and can be disabled.
- **No third-party layout code.** v1 themes are built-in layouts + token themes. No arbitrary JS/XAML/plugin execution.
- **No automatic start of third-party apps.** Never launch Everything/Listary on your own.
- **Windows Search is out of v1.** Do not implement a Windows Search provider unless `DECISIONS.md` changes.
- **MIT + no external PRs before v1.** Do not add a CLA, change the license, or open contribution gates without approval.
- **Scope is v0.1 only.** Do not implement v0.2 items opportunistically.

---

## 4. Planned repository layout

```text
src/                     React + TS frontend
  app/                   window entry + routing
  launcher/              ring + list renderers
  search/                search overlay and result UI
  settings/              settings pages
  theme/                 tokens and built-in layouts
  i18n/                  zh-CN.json, en-US.json
src-tauri/
  src/main.rs
  src/commands/          typed IPC surface
  src/platform/          hotkey, launch, shell, icons
  src/search/            providers, ranking, cancellation
  src/catalog/           Start Menu, UWP, App Paths
  src/config/            load/save/migrate/validate
  src/state/             session lock, tray, single instance
docs/                    design and process docs
docs/diagrams/           Archify JSON sources
docs/assets/             README screenshots
orbit-hub-runtime.html   generated architecture diagram
orbit-hub-state.html     generated state machine
docx/                    exported Word/PDF documents
```

Do not create a second app or a local HTTP server. The architecture is one Tauri process with a typed in-process bridge.

---

## 5. Planned commands

Once the scaffold exists, these are the expected commands. Verify them against `package.json` / `Cargo.toml` before running.

```bash
pnpm install
pnpm dev                 # Vite UI in a browser
pnpm tauri dev           # full Tauri app on Windows
pnpm test                # Vitest
pnpm lint
pnpm exec tsc --noEmit
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
pnpm tauri build         # NSIS + app bundle
```

On Linux, UI-only work can run in Vite; native/hook work must be tested on Windows 11 24H2.

---

## 6. Working agreement

For every task:

1. **Restate the task** in one or two sentences and list the files you expect to touch.
2. **Check `DECISIONS.md`** for constraints. If the task conflicts, stop.
3. **Make the smallest coherent change.** One concern per change; no drive-by refactors.
4. **Add or update tests** for logic. Windows-only behavior needs a manual checklist entry.
5. **Run the relevant verification commands.** Report exact commands and results.
6. **Update docs** when behavior, config, IPC, or UI changes.
7. **Self-review the diff** for accidental scope, secrets, and dead code.

Do not:

- rewrite unrelated files to “clean up”;
- add dependencies without a concrete reason;
- add a plugin system, telemetry, or a cloud service;
- commit `.archify/`, `node_modules/`, `target/`, `dist/`, logs, or secrets;
- run destructive git commands (`reset --hard`, `clean -fdx`, force-push) without explicit approval.

---

## 7. Code standards

### TypeScript / React

- `strict: true`; avoid `any`. Prefer discriminated unions for item/config types.
- Function components and hooks. Zustand for UI state; no global mutable singletons.
- Keep platform calls behind `src/lib/ipc.ts` (or equivalent typed client).
- All user-facing strings go through i18n catalogs; no hard-coded Chinese/English in components.
- Theme values come from CSS variables/tokens; no hard-coded colors, radii, or shadows.
- Respect `prefers-reduced-motion`; disable idle breathing and stagger when reduced.
- Never render untrusted HTML. URLs are http/https only in v1.

### Rust

- `cargo fmt` and `clippy -D warnings` clean.
- Use `thiserror` for typed errors and `tracing` for logs. Avoid `unwrap`/`expect` on user or OS input.
- Never block the UI thread or the hook callback. Use channels/tasks.
- Validate paths and URLs before launching. Use `ShellExecuteExW` for elevation; do not build shell strings.
- Keep COM/Win32 code in `src-tauri/src/platform/` and wrap it in safe interfaces.
- Config writes are atomic (temp file + rename) and keep a backup before migration.

### Data and IPC

- Every command has a typed request/response; generate TS types with `tauri-specta`.
- Config changes emit a `config-changed` event; the frontend never writes the file directly.
- Item IDs are stable UUIDs; category IDs are fixed (`files`, `websites`, `applications`, `terminal`, `search`, `settings`).
- No secrets in config. No arbitrary scripts beyond explicit terminal/application items.

### Security

- The app runs non-elevated. Admin items prompt UAC every time; no silent elevation.
- No auto-start of third-party apps; no background network calls except explicit favicon fetch and user-triggered browser.
- Local logs must not contain full command lines with secrets; redact when needed.
- Themes/config are data, not code. Do not add eval, dynamic import of user files, or remote scripts.

---

## 8. Windows-specific verification

Before calling a Windows feature done, test on 24H2:

- Bare Win tap opens/closes the ring; Win+S opens Search; Alt+Space fallback works.
- Win+E / Win+L / Win+Tab / Win+Shift+S still behave; no stuck Win key.
- IME composition does not trigger search or execute on candidate confirmation.
- Fullscreen game/video suppresses the launcher (or follows the configured policy).
- Multi-monitor: cursor monitor, per-monitor DPI, clamp near edges/taskbar.
- UAC on and off: admin terminal/app items; non-elevated launcher; focus return.
- Explorer restart, lock screen, sleep/resume, RDP: no crash loop; safe mode works.
- Everything running/not running/elevated; Listary API enabled/disabled; no provider.

If you cannot test on Windows, say so explicitly and leave a manual checklist item. Do not claim Windows behavior from a Linux build.

---

## 9. Forbidden v1 scope

Do not implement, even if it seems easy:

- Android client, plugin system, marketplace, cloud sync;
- AI assistant, web search in the background, clipboard history, window switcher;
- Windows Search / SystemIndex provider;
- drag-and-drop onto the ring;
- recent items, search history, pinning;
- third-party layout themes or arbitrary theme code;
- auto-update, code signing, Microsoft Store;
- touch gestures;
- Steam/Epic library indexing;
- automatic startup of Everything/Listary.

Put new ideas in `docs/ROADMAP.md` under v0.2+; do not add them to v0.1.

---

## 10. Definition of done

A task is done only when:

- The acceptance criteria in the issue/doc are met.
- Relevant Rust/Vitest tests pass; `tsc`, lint, `cargo fmt`, `clippy` pass.
- Windows manual smoke is recorded for native behavior.
- Performance budgets are respected (show <100 ms warm, idle <150 MB, app search <30 ms, file first results <300 ms with Everything).
- Docs updated: `DECISIONS.md` for decisions, `docs/UX.md` for interaction, `docs/DATA-MODEL.md` for schema, `docs/ARCHITECTURE.md` for modules/IPC.
- No new warnings, no secrets, no telemetry, no v0.2 scope.
- Commit message follows Conventional Commits.

---

## 11. Current phase and next steps

Current: **Phase 0 complete (docs/design)**.

Next, in order:

1. **Win hook spike** — bare Win/Win+S, combo passthrough, Start-menu masking, safe mode, session lock, IME/fullscreen tests.
2. **Tauri window spike** — transparent launcher, cursor positioning, per-monitor DPI, focus restore, normal settings window.
3. **Provider/icon spike** — Everything IPC/HTTP, Listary HTTP, Explorer fallback, Shell icon extraction/favicon cache.
4. **Scaffold** — Tauri 2 + React/TS, config, i18n, theme tokens, tray, single instance, CI.

Do not start with visual polish. The hook and window behavior are the make-or-break risks.

---

## 12. Ambiguity and decision changes

- If a requirement is missing, add an **Open question** to `docs/DEVELOPMENT.md` or ask the maintainer; do not guess silently.
- If a locked decision must change, append a new dated entry to `DECISIONS.md` with the reason, impact, and migration. Update the diagrams/docs in the same change.
- Generated diagrams: edit `docs/diagrams/*.json`, then regenerate the root HTML with Archify. Do not hand-edit the HTML.
- Never change the license or PR policy without an explicit maintainer decision.
