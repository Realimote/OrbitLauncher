# win-hook spike (Phase 1b, Windows 11 24H2)

Throwaway experiment. Answers: can a non-elevated low-level keyboard hook
reliably take over bare Win / Win+S, pass combos through, mask Start, acquire
focus 100/100, and degrade safely?

- Timebox: 3 working days. One log page per day (`LOG-TEMPLATE.md` → `../../logs/`).
- Pure classification logic is in `core/platform-logic` (Linux-tested). This
  harness wires it to the real `WH_KEYBOARD_LL` on Windows.
- Pass/fail criteria: `docs/ROADMAP.md` §1.1 and `docs/DEVELOPMENT.md` §15 Hook.
- Run on Windows only. On Linux this binary prints a notice; run
  `cargo test -p platform-logic` instead.

Do not productize. Record an explicit pass/fail decision per Q-009.
