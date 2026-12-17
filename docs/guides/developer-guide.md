# Developer Guide

## Prerequisites

- Node.js 20+ with npm
- Rust stable via `rustup` (`rustup component add rustfmt clippy`)
- Python 3.11+
- Platform build dependencies (full commands per OS in [`INSTALL.md`](../INSTALL.md)):
  - **Ubuntu/Debian:** `sudo apt-get update && sudo apt-get install -y libwebkit2gtk-4.1-dev libx11-dev libxtst-dev libasound2-dev patchelf libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`
  - **macOS:** `xcode-select --install`
  - **Windows:** Visual Studio Build Tools (C++ workload) + WebView2 runtime

## Clone and install

```bash
git clone https://github.com/ud5495/OpenDive.git
cd OpenDive
git remote add upstream https://github.com/ud5495/OpenDive.git

npm ci

python -m venv .venv
# Windows: .venv\Scripts\activate
source .venv/bin/activate
pip install -r sidecar/requirements.txt ruff pytest
```

## Run in development

```bash
# full app (Tauri starts Vite via beforeDevCommand)
npm run tauri dev

# frontend only
npm run dev

# sidecar standalone (protocol smoke test)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"sys.ping","params":{}}' | python3 sidecar/main.py
```

During scaffold phase the Rust side spawns/uses the sidecar binary path; for dev you can run the Python sidecar directly. `scripts/dev.sh` wraps the basic flow.

## Tests and checks

```bash
# Rust (from repo root)
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cd ..

# Python
ruff check sidecar/
pytest sidecar/ -q

# Frontend
npm run lint
npm run test -- --run
npm run build
```

CI runs these on Linux/Windows/macOS for Rust plus Python and frontend jobs. Keep CI green.

## Build the sidecar

```bash
bash scripts/build-sidecar.sh x86_64-unknown-linux-gnu
# Windows: bash scripts/build-sidecar.sh x86_64-pc-windows-msvc
# macOS:   bash scripts/build-sidecar.sh aarch64-apple-darwin   (run on macOS)
```

This runs PyInstaller via `sidecar/pyinstaller.spec` (single-file build, because Tauri's `externalBin` copies one file per sidecar) and copies the result to `src-tauri/binaries/opendive-sidecar-<target-triple>[.exe]`, which is where Tauri's `externalBin` looks. `binaries/` is gitignored. PyInstaller cannot cross-compile: build on each target OS/arch. CI uses a placeholder file for compile-only checks (see `.github/workflows/ci.yml`).

## Build release bundles

```bash
# Linux
cargo tauri build --target x86_64-unknown-linux-gnu --bundles deb,appimage

# Windows
cargo tauri build --target x86_64-pc-windows-msvc --bundles msi,nsis

# macOS (per arch; run on matching runner)
cargo tauri build --target aarch64-apple-darwin --bundles dmg,app
cargo tauri build --target x86_64-apple-darwin --bundles dmg,app
```

Install Tauri CLI if plain `cargo tauri` is unavailable: `cargo install tauri-cli --version "^2" --locked` (or use `npm run tauri`).

Signing/notarization: see `packaging/macos/sign_notarize.sh` and `packaging/windows/sign.ps1`. Secrets are CI-only; fork PRs never receive them.

## Project layout

Start with [`docs/codebase-map.md`](../codebase-map.md) — it lists every file's role and a "where to change X" table.

## Architecture essentials

Read [`docs/architecture.md`](../architecture.md). Key invariants:

1. Canonical coordinates are physical pixels; only `act::coords::CoordinateMapper` converts to platform coordinates.
2. Every action checks the cancel token; shell children run in a process group and are killed on cancel.
3. No media written to disk; audit logs are metadata/redacted text only.
4. All actions pass `safety::gate` before execution.
5. Capture ring is bounded and encoded; history is token-budgeted.
6. `.brain/` and `.skills/` are local-only and never committed.

## Commit & PR rules

Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`). One feature/fix per PR; link the issue. Safety-related changes need tests and a "Safety impact" note. Full details in [`CONTRIBUTING.md`](../../CONTRIBUTING.md).

## Debugging tips

- Sidecar: set `OPENDIVE_SIDECAR_DEBUG=1` for stack traces; logs go to stderr.
- Rust: `RUST_LOG=debug npm run tauri dev` (tracing can be wired as modules land).
- Tauri: run with `npm run tauri dev` and inspect the webview devtools.
- Config paths: repo defaults in `config/`; user overrides in `~/.opendive/config.yaml`.

## Adding a tool or adapter

See [`plugin-guide.md`](plugin-guide.md).
