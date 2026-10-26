# Contributing

## Current policy (v0.1.0)

**No external pull requests before the v0.1.0 release.** Orbit Hub is being
built solo-first. Issues and design feedback are welcome; code contributions
may open after v0.1.0 with a lightweight CLA/DCO so the project can be
relicensed if needed.

## Before v0.1.0

- Read [`DECISIONS.md`](DECISIONS.md), [`AGENTS.md`](AGENTS.md), and
  [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).
- Use GitHub Issues for reproducible bugs and concrete proposals.
- Do not open a PR that changes a locked decision; open an issue first.
- Report security issues privately, not in a public issue. See
  [`SECURITY.md`](SECURITY.md).

## After v0.1.0 (planned)

1. Open an issue describing the change and the acceptance criteria.
2. Wait for a maintainer to confirm scope and design.
3. Keep the change small; one concern per PR.
4. Add tests and update the relevant docs.
5. Run the verification commands listed in `AGENTS.md`.
6. Sign the CLA (or DCO, to be decided) when prompted.
7. Use Conventional Commits.

AI-assisted contributions are welcome if you:

- disclose that the code was AI-assisted;
- review and understand every line you submit;
- add tests and run the verification commands yourself;
- do not submit generated code that conflicts with `DECISIONS.md`.

## What not to send

- v0.2 features (Windows Search, drag-to-ring, recents/pin, token packages,
  auto-update, Android, List theme, desktop blur, favicon `<link>` parsing,
  Everything HTTP fallback).
- Telemetry, analytics, cloud services, or background network calls.
- Third-party code with an incompatible license.
- Drive-by refactors, formatting-only PRs, or dependency churn.
- Secrets, certificates, API keys, or personal data.

## License

By contributing, you agree that your contribution is licensed under the MIT
License in [`LICENSE`](LICENSE).
