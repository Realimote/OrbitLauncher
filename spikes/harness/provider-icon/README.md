# provider-icon spike (Phase 1b, Windows 11 24H2)

Throwaway experiment. Answers: do Everything IPC (no HTTP), Listary HTTP,
Explorer fallback, probe cache, Shell icons, and `/favicon.ico` work and fail
visibly in settings?

- Timebox: 2 working days. One log page per day (`LOG-TEMPLATE.md` → `../../logs/`).
- Pure framing/URL/cache logic is in `core/provider-logic` (Linux-tested).
  The Windows console probe currently exercises Shell icon extraction.
- Pass/fail criteria: `docs/ROADMAP.md` §1.3 and `docs/DEVELOPMENT.md` §15 Provider.
- Everything is IPC-only; never enable HTTP, never auto-start third-party apps.
- Run on Windows only. On Linux run `cargo test -p provider-logic` instead.

Do not productize. Record an explicit pass/fail decision per Q-009.

## Shell icon probe

Build on Linux with `cargo xwin build -p provider-icon --target x86_64-pc-windows-msvc`
from `spikes/`. Run the executable on Windows with paths to existing executables,
shortcuts, and folders. It prints all rows with placeholders, then reports icon
availability by row as two COM workers finish. If an icon has not returned within
three seconds, the probe keeps the placeholder and exits without waiting for the
Shell worker to return. The file-type fallback can report a generic icon for
a missing path.

Try one known slow or offline path followed by a local path. Record whether all
placeholders print immediately, the local icon arrives independently, and the
slow row keeps its placeholder at the deadline. UWP and in-window layout checks
remain part of the provider/icon spike.
