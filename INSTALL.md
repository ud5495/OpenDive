# Installing OpenDive

This page covers system dependencies for **building and running OpenDive from source**.
For end-user installers see [Releases](https://github.com/ud5495/OpenDive/releases) and
[`docs/guides/user-guide.md`](docs/guides/user-guide.md).

## Quick system deps (Linux — Ubuntu/Debian)

Tauri needs WebKitGTK 4.1 and a few X11/audio headers. On Ubuntu 24.04+ / Debian:

```bash
sudo apt-get update
sudo apt-get install -y libwebkit2gtk-4.1-dev
```

For a full build environment (Tauri + input injection + audio + packaging), install the
complete set:

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential curl wget file \
  libwebkit2gtk-4.1-dev \
  libx11-dev libxtst-dev libasound2-dev patchelf \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

Verify WebKitGTK is found by `pkg-config`:

```bash
pkg-config --modversion webkit2gtk-4.1
# prints something like 2.52.6
```

If you are root or inside a container, drop `sudo`:

```bash
apt-get update && apt-get install -y libwebkit2gtk-4.1-dev
```

### Other Linux distributions

```bash
# Fedora
sudo dnf install webkit2gtk4.1-devel libx11-devel libXtst-devel alsa-lib-devel patchelf

# Arch
sudo pacman -S webkit2gtk-4.1 base-devel libx11 libxtst alsa-lib patchelf
```

## macOS

```bash
xcode-select --install
```

Tauri uses system WebKit. On first run, grant Screen Recording, Accessibility, and
Microphone permissions in System Settings → Privacy & Security.

## Windows

- Install **Visual Studio Build Tools** with the *Desktop development with C++* workload.
- Install the **WebView2 Runtime** (preinstalled on Windows 11; installed by the Tauri
  installer on Windows 10).
- PowerShell 5+ is used for the `shell` tool.

## Common toolchains

| Tool | Version | Install |
|---|---|---|
| Node.js + npm | 20+ | https://nodejs.org or `nvm install 20` |
| Rust | stable | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` then `rustup component add rustfmt clippy` |
| Python | 3.11+ | https://www.python.org or your package manager |

## Clone and install project deps

```bash
git clone https://github.com/ud5495/OpenDive.git
cd OpenDive

npm ci

python3 -m venv .venv
source .venv/bin/activate          # Windows: .venv\Scripts\Activate.ps1
pip install -r sidecar/requirements.txt -r sidecar/requirements-dev.txt
```

`sidecar/requirements-dev.txt` adds ruff and pytest; `sidecar/requirements.txt` adds the
runtime automation backends (Playwright, accessibility/OCR packages).

## Verify the setup

```bash
# Rust compile check (needs libwebkit2gtk-4.1-dev on Linux)
cd src-tauri && cargo check && cd ..

# Sidecar protocol smoke test
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"sys.ping","params":{}}' | python3 sidecar/main.py

# Frontend checks
npm run lint && npm run test -- --run && npm run build
```

Run the app in development:

```bash
npm run tauri dev
```

If `cargo check` fails with `Package webkit2gtk-4.1 was not found in the pkg-config search path`,
install `libwebkit2gtk-4.1-dev` with the apt command at the top of this file.

## Troubleshooting

- **`pkg-config` still can't find WebKitGTK:** run `sudo apt-get update` first; on older
  Ubuntu/Debian releases upgrade to a version that ships `libwebkit2gtk-4.1-dev`.
- **Linux linker errors about `xdo` / `appindicator`:** install `libxdo-dev` and
  `libayatana-appindicator3-dev` (included in the full command above).
- **`cargo tauri` not found:** `cargo install tauri-cli --version "^2" --locked` or use
  `npm run tauri`.
- More help: [`docs/troubleshooting.md`](docs/troubleshooting.md).
