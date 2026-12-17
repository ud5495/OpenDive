# Security Policy

## Supported versions

OpenDive is pre-1.0. Security fixes land on `main` and the latest release.

| Version | Supported |
|---|---|
| `main` | ✅ |
| latest `0.x` release | ✅ |
| older releases | ❌ |

## Reporting a vulnerability

**Do not open a public issue.**

Use GitHub's private vulnerability reporting: **Security → Advisories → Report a vulnerability** on this repository. If that is unavailable, email **security@opendive.example** (replace with the real maintainer address before launch).

Please include:

- affected version/commit and platform
- a description of the issue and impact
- reproduction steps or a proof of concept
- any suggested fix or mitigation

We will acknowledge within 72 hours, keep you informed, and credit you in the advisory and CHANGELOG unless you prefer otherwise. We aim for a 90-day coordinated disclosure window.

## Threat model (summary)

OpenDive is a computer-use agent: it observes the screen, listens to the microphone, injects input, runs shell commands, and calls external model providers. In scope:

- **Prompt injection from screen content** causing unsafe actions.
- **Policy bypass** via obfuscated shell commands, inline interpreters, or file-based scripts.
- **Input injection** into unintended targets; secure desktops (Windows UAC, macOS secure input) must remain inaccessible.
- **Data leakage** of screen/audio/transcripts beyond the selected provider.
- **Secret exposure** through logs, audit records, or crash reports.
- **Local attack surface** from sidecar RPC, browser debugging ports, or plugin loading.
- **Supply chain** risks in Rust/npm/Python dependencies.

Out of scope: vulnerabilities requiring physical access to an unlocked machine, social engineering, or actions the user explicitly confirms.

## Hardening expectations

- API keys: env vars or OS secure store; never logged.
- Audit log: local only, mode `0600`, rotation; secret-bearing fields redacted.
- Browser CDP attach: loopback only, explicit opt-in, random port, closed after use.
- Plugins: explicit opt-in loading, validated manifests.
- Sidecar: JSON-RPC over stdio only; no network listener.
- Shell: process groups/Job Objects, timeouts, kill-switch cancellation.

## Safety limitations

The policy engine is heuristic defense-in-depth, **not a sandbox**. Confirmations, rate limits, audit logging, and strict mode reduce risk but cannot guarantee prevention of a determined adversarial model. See [`docs/guides/safety-guide.md`](docs/guides/safety-guide.md).
