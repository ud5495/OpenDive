# Contributing to OpenDive

Thanks for wanting to help. OpenDive is a big project — there is room for Rust, TypeScript/React, Python, platform automation, docs, design, testing, and community work.

**First response SLA:** a maintainer aims to respond to every issue/PR within ~48 hours. If we miss it, ping us politely in the thread.

## Ways to contribute

- Pick a `good first issue` and comment **"I'll take this"** so others know.
- Fix a bug, add a test, improve docs, or review a PR.
- Improve Windows/macOS/Linux platform support.
- Add a model adapter (OpenAI/Anthropic/Gemini/Ollama/etc.).
- Help with accessibility, i18n, or onboarding docs.
- Answer questions in GitHub Discussions.

If you are unsure where to start, open a Discussion or comment on an issue.

## Development setup

Prerequisites:

- Node.js 20+ and npm
- Rust stable (`rustup`) with `rustfmt` and `clippy`
- Python 3.11+
- Platform deps:
  - **Ubuntu/Debian:** `sudo apt install libwebkit2gtk-4.1-dev libx11-dev libxtst-dev libasound2-dev patchelf`
  - **macOS:** Xcode Command Line Tools
  - **Windows:** VS Build Tools + WebView2 runtime

```bash
git clone https://github.com/<your-user>/OpenDive.git
cd opendive
git remote add upstream https://github.com/ud5495/OpenDive.git

npm ci
python -m venv .venv
# Windows: .venv\Scripts\activate
source .venv/bin/activate
pip install -r sidecar/requirements.txt ruff pytest

# run
npm run dev          # frontend only
npm run tauri dev    # full app

# sidecar smoke test
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"sys.ping","params":{}}' | python3 sidecar/main.py
```

See [`docs/guides/developer-guide.md`](docs/guides/developer-guide.md) and [`docs/codebase-map.md`](docs/codebase-map.md) for the full map.

## Code style & checks

Run these before pushing (CI enforces the same):

```bash
# Rust
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cd ..

# Python sidecar
ruff check sidecar/
pytest sidecar/ -q

# Frontend
npm run lint
npm run test -- --run
npm run build
```

Conventions:

- **Rust:** `cargo fmt`, clippy clean, small focused modules, tests in-module or `tests/`.
- **TypeScript/React:** Prettier + ESLint; components under `src/components/`, state under `src/stores/`.
- **Python:** `ruff`; keep sidecar handlers pure and mockable; platform imports inside platform branches.
- **Commits:** [Conventional Commits](https://www.conventionalcommits.org/) — `feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`. Example: `fix(capture): handle mixed-DPI monitor offsets`.
- **Safety changes:** any change to `src-tauri/src/safety/` or `config/safety.yaml` needs tests and a short note in the PR under "Safety impact".
- **Docs:** if you change behavior, commands, config keys, or files, update the matching doc and `docs/codebase-map.md`.

## Pull request process

1. Branch from `main`: `git checkout -b fix/short-description`.
2. Keep PRs small — one feature or fix per PR. Link the issue: `Closes #123`.
3. Fill out the PR template, including how you tested and which OSes you tried.
4. Wait for CI (Linux/Windows/macOS Rust, Python, frontend). Red CI is not merged.
5. Address review comments; push to the same branch.
6. A maintainer squash-merges when approved and green. You stay credited in git history and CHANGELOG.

## Issues & templates

- Use the **Bug report** or **Feature request** templates.
- For security issues **do not open a public issue** — use GitHub Security Advisories (see [`SECURITY.md`](SECURITY.md)).
- For questions/ideas use [Discussions](https://github.com/ud5495/OpenDive/discussions).

## Keeping your fork in sync

```bash
git fetch upstream
git checkout main
git merge upstream/main
git push origin main
```

## Community expectations

Be kind and constructive. Review the code, not the person. "Nice approach — can we also handle X?" is the tone we want. All participants follow [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Local-only AI workspace

If you use AI coding agents, you may keep your own local `.brain/` and `.skills/` directories. They are **gitignored and must never be committed**. Never copy secrets, private data, or these local files into PRs.
