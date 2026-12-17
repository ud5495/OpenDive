# Maintainers

OpenDive is a community project. Maintainers own areas, triage issues, review PRs, and make releases.

| Area | Scope | Owner(s) |
|---|---|---|
| Core / agent loop | `src-tauri/src/agent/`, `commands.rs` | @opendive/core (TBD) |
| Capture / encode | `src-tauri/src/capture/` | TBD |
| Input / coordinates / shell | `src-tauri/src/act/` | TBD |
| Safety & audit | `src-tauri/src/safety/`, `config/safety.yaml` | TBD (2 reviewers required for safety changes) |
| Model adapters / STT | `src-tauri/src/llm/` | TBD |
| Sidecar / UIA / browser | `sidecar/` | TBD |
| Frontend / overlay | `src/` | TBD |
| Docs / community | `docs/`, `README.md`, issue triage | TBD |
| Release engineering | `scripts/`, `packaging/`, `.github/workflows/` | TBD |

## Responsibilities

- First response to issues/PRs within ~48h where possible.
- Keep 5–10 `good first issue` items open.
- Review PRs for correctness, tests, docs, and safety impact.
- No direct pushes to `main`; all changes via PR with green CI and one review.
- Security reports handled via private advisories only.
- Releases tagged `vX.Y.Z` from `main`; update `CHANGELOG.md` and credit contributors.

## Becoming a maintainer

Contributors who land several quality PRs, review thoughtfully, and help in Discussions/issue triage may be invited as collaborators or area maintainers. Add them here with consent.
