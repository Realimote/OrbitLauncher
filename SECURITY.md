# Security Policy

## Reporting a vulnerability

**Do not open a public issue for a security vulnerability.**

Use GitHub's private security advisory flow on this repository
(**Security → Report a vulnerability**) once the repository is public. Until
then, contact the maintainer through the same private channel used for the
project.

Please include:

- affected version/commit;
- Windows build (e.g. 24H2 / 26100);
- whether UAC is enabled;
- reproduction steps and expected/actual behavior;
- relevant local logs (redact secrets and personal paths if needed).

## Supported versions

No release exists yet. Once v0.1 ships, security fixes target the latest v0.1.x
and the current main branch.

## Scope

High-value areas:

- the low-level keyboard hook and Win-key takeover;
- `ShellExecuteEx` / UAC elevation paths and command construction;
- config import, hand-edited JSON, and command/terminal items;
- Everything IPC and Listary HTTP integration (Everything HTTP is out of v1);
- URL handling (http/https only in v1);
- theme/token loading (must not execute third-party code);
- updater and installer (v0.2).

Out of scope: vulnerabilities in Everything, Listary, Windows Terminal, or
Windows itself; report those upstream.

## Design commitments

- The app runs non-elevated; admin actions prompt UAC per item.
- No silent elevation, no scheduled-task elevation backdoor.
- No telemetry, no crash uploads, local rolling logs only.
- No background network calls; web opens only on explicit user action.
- No automatic startup of third-party apps.
- No arbitrary code in themes; v1 themes are built-in layouts + tokens.
- The hook runs on its own thread and must never block on UI, disk, or network.

See [`docs/SECURITY.md`](docs/SECURITY.md) for the full threat model.
