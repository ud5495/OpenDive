# OpenDive

**An open-source, cross-platform, model-agnostic computer-use agent — a clean-room functional clone of OpenAI Skydive.**

Tell your computer what you want, by voice or text. Watch it work. Interrupt it any time. Bring your own model.

> **Status: early scaffold (v0.1.0-dev).** The architecture, protocol, safety model, docs, and CI are in place; capture/input/model adapters are being implemented phase by phase. See the roadmap in [`plan.md`](plan.md).

---

## Why OpenDive

- **Fast** — continuous screen/audio streaming for realtime-capable models, latest-frame streaming for turn-based APIs. Local overhead is measured separately from model latency.
- **Model-agnostic** — OpenAI, Anthropic, Google, or local models (Ollama/vLLM). Realtime sessions where supported; automatic fallback.
- **Observable** — transparent overlay highlights elements, draws the agent cursor path, and shows text bubbles.
- **Interruptible** — move the mouse, press `Esc` twice, hit the stop button, or use the panic hotkey. You always win.
- **Safe by default** — pre-action policy gate, Skydive-style confirmation pause for destructive actions (strict mode denies on timeout), rate limits, local audit log.
- **Private** — no screen video or microphone audio is written to disk by default.
- **Open** — Apache-2.0. Add tools, model adapters, and platform backends.

## Install & Setup

### Prebuilt (when releases are available)

| Platform | Download | Notes |
|---|---|---|
| Windows 10/11 (x64, ARM64) | `.msi` / `.exe` from [Releases](https://github.com/ud5495/OpenDive/releases) | First release target |
| macOS 13+ (Intel, Apple Silicon) | `.dmg` from Releases | Grant Screen Recording + Accessibility + Microphone on first run |
| Linux (x64, X11) | `.deb` / `.AppImage` from Releases | Wayland support is experimental; see troubleshooting |

### First run

1. Launch OpenDive from the tray/dock.
2. Complete onboarding: grant OS permissions (macOS: Screen Recording, Accessibility, Microphone; Windows: no elevation required).
3. Pick a model profile in **Settings** and add your API key (or point at a local Ollama server).
4. Type or speak a task. Press the start/stop hotkey (default `Ctrl+Shift+Space`) or use the stop button.

> Safety: destructive actions show a 3-second countdown and proceed Skydive-style if you don't click **Deny**. Use **Strict** safety to deny on timeout. Nothing is executed before the policy gate.

### Build from source

Prerequisites: Node 20+, Rust stable, Python 3.11+, platform build deps (see [`INSTALL.md`](INSTALL.md) for per-OS install commands, including `sudo apt-get install -y libwebkit2gtk-4.1-dev` on Ubuntu/Debian).

```bash
git clone https://github.com/ud5495/OpenDive.git
cd OpenDive
npm ci
python -m venv .venv && . .venv/bin/activate
pip install -r sidecar/requirements.txt
npm run tauri dev
```

Full setup, tests, sidecar builds, and packaging: [`INSTALL.md`](INSTALL.md) and [`docs/guides/developer-guide.md`](docs/guides/developer-guide.md).

## Quickstart (dev)

```bash
# terminal 1 — frontend dev server
npm run dev

# terminal 2 — Tauri shell
npm run tauri dev

# sidecar protocol smoke test
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"sys.ping","params":{}}' | python3 sidecar/main.py
```

## Documentation map

| Document | What it covers |
|---|---|
| [`plan.md`](plan.md) | Full functional specification, architecture, safety, phases, OSS workflow |
| [`INSTALL.md`](INSTALL.md) | System dependencies and build-from-source install commands (incl. `libwebkit2gtk-4.1-dev`) |
| [`docs/codebase-map.md`](docs/codebase-map.md) | **Which file does what**, entry points, module map, "where to change X" |
| [`docs/architecture.md`](docs/architecture.md) | System design, transports, data flow, invariants |
| [`docs/guides/user-guide.md`](docs/guides/user-guide.md) | Install, permissions, usage, safety levels, uninstall |
| [`docs/guides/developer-guide.md`](docs/guides/developer-guide.md) | Dev setup, run, test, build, package |
| [`docs/guides/plugin-guide.md`](docs/guides/plugin-guide.md) | Add a tool, model adapter, or sidecar method |
| [`docs/guides/safety-guide.md`](docs/guides/safety-guide.md) | Policy engine, confirmations, limitations, customization |
| [`docs/models.md`](docs/models.md) | Model profiles, API keys, local models, costs |
| [`docs/api/tools.md`](docs/api/tools.md) | Normalized tool schema |
| [`docs/api/sidecar.md`](docs/api/sidecar.md) | JSON-RPC sidecar protocol |
| [`docs/api/tauri-commands.md`](docs/api/tauri-commands.md) | Frontend ↔ Rust IPC commands and events |
| [`docs/troubleshooting.md`](docs/troubleshooting.md) | Common problems and fixes |

## Contributing

We want contributors. Start here:

1. Read [`CONTRIBUTING.md`](CONTRIBUTING.md) — setup, style, commit convention, PR process.
2. Pick a [`good first issue`](https://github.com/ud5495/OpenDive/labels/good%20first%20issue) and comment "I'll take this".
3. Fork → branch → PR. CI runs on every PR; first response within ~48h.
4. Be kind. Credit is permanent.

Questions and ideas: [Discussions](https://github.com/ud5495/OpenDive/discussions). Security: see [`SECURITY.md`](SECURITY.md) — never open a public issue for vulnerabilities.

## Safety & privacy summary

- Every action passes a policy gate before execution.
- Destructive actions require confirmation; default is a visible countdown pause, then proceed (Skydive-style). `Strict` mode denies on timeout.
- All actions are logged locally with redacted content (`~/.opendive/audit.log`, mode 0600). Full safety records are local only.
- Screen frames and microphone audio are held in memory only. No disk writes unless you explicitly enable recording.
- Cloud models receive frames/audio/transcripts; that data is governed by the provider you select. Onboarding says this plainly.
- Policy matching is heuristic defense-in-depth, not a security sandbox. See [`docs/guides/safety-guide.md`](docs/guides/safety-guide.md).

## License

Apache-2.0. See [`LICENSE`](LICENSE).

OpenDive is an independent project. It is not affiliated with, endorsed by, or sponsored by OpenAI. Skydive is a product of OpenAI; OpenDive is a clean-room implementation based on publicly observable behavior and public documentation.
