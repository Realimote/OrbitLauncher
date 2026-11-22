# provider-icon spike (Phase 1b, Windows 11 24H2)

Throwaway experiment. Answers: do Everything IPC (no HTTP), Listary HTTP,
Explorer fallback, probe cache, Shell icons, and `/favicon.ico` work and fail
visibly in settings?

- Timebox: 2 working days. One log page per day (`LOG-TEMPLATE.md` → `../../logs/`).
- Pure framing/URL/cache logic is in `core/provider-logic` (Linux-tested). This
  harness wires it to real Everything/Listary/Shell on Windows.
- Pass/fail criteria: `docs/ROADMAP.md` §1.3 and `docs/DEVELOPMENT.md` §15 Provider.
- Everything is IPC-only; never enable HTTP, never auto-start third-party apps.
- Run on Windows only. On Linux run `cargo test -p provider-logic` instead.

Do not productize. Record an explicit pass/fail decision per Q-009.
