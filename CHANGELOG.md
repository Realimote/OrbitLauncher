# Changelog

All notable changes to Orbit Hub are documented here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Initial design and decision set for the Windows 11 v1.
- `DECISIONS.md` — locked v1 decisions, accepted defaults, v0.2 backlog.
- `AGENTS.md` — AI coding agent operating manual.
- `README.md` and `README.zh.md` — bilingual project overview.
- `docs/` — architecture, UX, data model, search, development, roadmap,
  testing, release, security, and glossary.
- `docs/diagrams/orbit-hub-runtime.html` — interactive Windows runtime architecture diagram.
- `docs/diagrams/orbit-hub-state.html` — interactive ring/search state machine diagram.
- `docs/diagrams/` — Archify JSON sources + generated interactive HTML for both diagrams.
- `docs/assets/` — diagram previews used by the READMEs.
- `docx/` — reserved directory for exported Word/PDF documents.
- `spikes/` — Phase 1a Cargo workspace: platform-independent pure-logic crates
  (`core/platform-logic`, `core/data-logic`, `core/provider-logic`) with hermetic
  Linux unit tests, plus three Windows spike harness stubs + log templates.
  Prep code only; not the Tauri app scaffold.

### Changed

- 2026-10-26 design review: closed DI-01..DI-27 and added N1..N5
  (DI-28..DI-32); decisions amended in `DECISIONS.md`.
- v1 is now defined as v0.1.0; the PR gate is v0.1.0.
- v0.1.0 scope narrowed to the Ring slice: the List theme, desktop blur,
  favicon `<link>` parsing, per-item drag ordering, and the standalone
  diagnostics page moved to v0.2.
- Window model: ring-sized launcher; clicks inside the transparent window are
  swallowed and close it, clicks outside pass through. Focus failure does not
  show a focusless window.
- Hook self-heal every 60s; clean-exit marker on shutdown/logoff; session lock
  records session id and boot time.
- Everything is IPC-only; the HTTP server fallback was removed.
- Data model: `name: string | null`, `origin` on app items, unified icon
  objects, path existence is a warning instead of a hard error.
- Performance budget is a soft target with a tripwire; measurement includes
  WebView2 child processes and uses p50/p95.
- Search: `Ctrl+Shift+C` copies the result path; `Ctrl+C` stays native.
- 2026-11-22 repo tidy: relocated the two generated diagram HTML files from the
  repo root into `docs/diagrams/` (content unchanged); Q-008 amended. The empty
  `docx/` placeholder is kept. Review-issue count corrected to 32 (27 + N1..N5).
- 2026-11-22 roadmap: Phase 1 split into 1a (Linux spike prep in `spikes/`,
  platform-independent pure logic + hermetic tests) and 1b (Windows 11 24H2
  spikes, 3/3/2-day timebox). Q-009 execution refinement; the scaffold gate and
  timebox are unchanged. AGENTS/ROADMAP/DEVELOPMENT/READMEs updated.

### Notes

- No application code, scaffold, or release exists yet.
- v0.1.0 is Windows 11 only. Android is a separate future repository/stack.
- MIT license; no external pull requests before v0.1.0.
