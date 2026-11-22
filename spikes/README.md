# spikes/ — Phase 1a prep workspace

Throwaway / prep code for the Orbit Hub Phase 1 spikes. **This is not the Tauri
app scaffold.** The scaffold (`src/` + `src-tauri/`) is gated on the Phase 1b
Windows spikes closing (DECISIONS Q-009).

## Layout

- `core/` — platform-independent pure logic, unit-tested hermetically on Linux:
  - `platform-logic` — hook key classifier, session-lock/clean-exit/safe-mode,
    `CommandLineBuilder`. Lifts into `src-tauri/src/{platform,state,launch}/`.
  - `data-logic` — config schema/validation/migration/round-trip, search
    ranking/matchTier/dedup/pinyin-initials. Lifts into `src-tauri/src/{config,search}/`.
  - `provider-logic` — Everything IPC framing, Listary types/URL, Explorer
    `search-ms:` URL, probe cache/backoff. Lifts into `src-tauri/src/search/providers/`.
- `harness/` — minimal Windows spike skeletons (Phase 1b), each with a README
  and a daily log template:
  - `win-hook`, `tauri-window`, `provider-icon`.
- `logs/` — one log page per spike day (Q-009). See `logs/README.md`.

## Run on Linux (now)

```bash
cd spikes
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
```

Core crates must not depend on Windows APIs; all OS/file/network IO is behind
traits with mocks so tests are hermetic (no network, no real system side
effects). Harness binaries print a notice on non-Windows platforms.

## Run on Windows 11 24H2 (Phase 1b)

Fill in and run the three harnesses within their 3/3/2-day timeboxes. Record a
log page per day and an explicit pass/fail decision per criterion. After 1b
closes, lift `core/*` pure logic into `src-tauri/` and discard the harnesses.

## Rules

- v0.1 scope only; no v0.2 features, no telemetry, no Tauri scaffold here.
- `thiserror` typed errors; no `unwrap`/`expect` on user/OS input.
- New dependencies need a concrete reason (AGENTS.md §6).
- Everything is IPC-only; never HTTP, never auto-start third-party apps.
