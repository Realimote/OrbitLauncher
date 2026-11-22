# Spike logs (Q-009)

One log page per spike day. Copy the relevant harness `LOG-TEMPLATE.md` here as
`<harness>-YYYY-MM-DD.md` (e.g. `win-hook-2026-11-25.md`).

Each page records: machine/OS, goal, observations, metrics, pass/fail per
criterion, and an explicit decision (continue / degrade / fail) with rationale.
A spike is declared passed by the maintainer against the observable criteria in
`docs/ROADMAP.md` §1.1–1.3. Daily log pages are local working records (gitignored);
record the explicit pass/fail decision in `DECISIONS.md` per Q-009. Do not commit
secrets or full command lines containing secrets.
