# Phase 1b-0 log — gpui-window (A-007 GPUI candidate)

> One page per day (Q-009). Daily pages are gitignored (`spikes/logs/`); the
> pass/fail decision is recorded in `DECISIONS.md` A-007. Copy this template to
> `spikes/logs/1b-0-YYYYMMDD.md`.

## Day / date / machine

- Date:
- Build host: Arch Linux (cargo-xwin cross-compile) / CI windows-latest
- Run host: Windows 11 24H2 (build ____), real machine / VM (reference only)
- gpui version: 0.2.2 ; windows crate: ____ ; rustc: ____

## What was tried

-

## Criteria results (observable)

| # | Criterion | Result | Evidence (screenshot / recording / number) |
|---|-----------|--------|--------------------------------------------|
| 1 | Build → runnable exe | ☐ pass ☐ fail | |
| 2 | Transparent/borderless/ring-sized/top/skip-taskbar; cursor monitor; per-monitor DPI; clamp | ☐ pass ☐ fail | |
| 3 | Inside-swallow / outside-pass click | ☐ pass ☐ fail | |
| 4 | Focus 100/100; retry once; fail→no show+toast; return on close | ☐ pass ☐ fail | |
| 5 | Bare Win/Win+S via platform-logic; tray; Alt+Space fallback | ☐ pass ☐ fail | |
| 6 | Idle memory ____ MB; hotkey→visible p50 ____ / p95 ____ ms | ☐ measured | |

## Blockers / surprises

-

## Decision (maintainer, Q-009)

- ☐ GPUI passes → propose superseding A-001 (dated DECISIONS entry + amend A-002/Q-003/Q-004/Q-005)
- ☐ GPUI fails → A-001 Tauri stays; next candidate: iced / egui / raw Win32+Skia
- ☐ Inconclusive → continue (timebox ~2 days; do not relax the 1b gate)
