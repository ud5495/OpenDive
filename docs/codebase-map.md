# Codebase Map — which file does what

This is the public map of the repository. It tells you where to look, where to change things, and how data flows. For the full design, see [`architecture.md`](architecture.md) and [`plan.md`](../plan.md).

## Entry points

| Entry point | Role |
|---|---|
| `src-tauri/src/main.rs` | Desktop binary entry; calls `opendive_lib::run()` |
| `src-tauri/src/lib.rs` | Builds Tauri app, registers state and IPC commands |
| `src-tauri/src/commands.rs` | All frontend ↔ Rust Tauri commands and emitted events |
| `src/main.tsx` | React app mount point |
| `src/App.tsx` | Root layout: chat, history, status, dialogs, overlay |
| `sidecar/main.py` | Python sidecar JSON-RPC server over stdin/stdout |
| `sidecar/src/dispatch.py` | Request dispatcher (thread pool, handler table, timeouts) |
| `scripts/dev.sh` | Local dev launcher |
| `scripts/build-sidecar.sh` | Build Python sidecar for a target triple into `src-tauri/binaries/` |

## Annotated tree

```
opendive/
├── README.md                     Storefront: pitch, install, quickstart, docs map, contributing
├── LICENSE                       Apache-2.0
├── INSTALL.md                    System deps + build-from-source install (libwebkit2gtk-4.1-dev, etc.)
├── CONTRIBUTING.md               How to join, setup, style, commits, PR flow
├── CODE_OF_CONDUCT.md            Contributor Covenant 2.1
├── SECURITY.md                   Threat model + private disclosure
├── CHANGELOG.md                  Keep a Changelog
├── MAINTAINERS.md                Areas and owners
├── plan.md                       Full v0.2 specification and roadmap
├── .github/
│   ├── ISSUE_TEMPLATE/           bug_report.yml, feature_request.yml, config.yml
│   ├── pull_request_template.md  PR checklist
│   ├── labels.yml                Label definitions
│   └── workflows/
│       ├── ci.yml                fmt/clippy/test (Rust), ruff/pytest (Py), lint/test/build (TS)
│       └── release.yml           tag → build sidecar + Tauri bundles → GitHub Release
├── docs/                         Public documentation (this folder)
├── config/
│   ├── models.yaml               Logical model profiles, transports, fallback chain, pricing
│   └── safety.yaml               Blocked patterns, confirm actions, rate limits, confirm timeout
├── src/                          React + TypeScript frontend (Vite)
│   ├── main.tsx                  Mounts <App />
│   ├── App.tsx                   Layout and IPC wiring
│   ├── components/
│   │   ├── ChatPanel.tsx         Task input (text/voice placeholder), transcript
│   │   ├── HistoryPanel.tsx      Action history list
│   │   ├── StatusBar.tsx         Session state + sidecar status
│   │   ├── ConfirmDialog.tsx     Confirm modal with countdown (Skydive-style default)
│   │   ├── SettingsPanel.tsx     Model, safety level, fps, mouse speed, hotkeys
│   │   ├── Onboarding.tsx        Permissions checklist
│   │   └── Overlay.tsx           Transparent overlay canvas (rects, arrows, text, cursor path)
│   ├── lib/
│   │   ├── confirm.ts            Countdown/effective-timeout pure helpers (+confirm.test.ts)
│   │   └── settings.ts           Settings load/save helpers
│   ├── stores/
│   │   ├── session.ts            Session state (Zustand)
│   │   ├── settings.ts           User settings state
│   │   └── actions.ts            Action history + pending confirmation
│   ├── test/setup.ts             Vitest/jsdom setup
│   ├── styles/main.css           Base styles
│   └── types.ts                  Shared TS contracts (Settings, ConfirmRequest, DrawOp, …)
├── src-tauri/                    Rust core (Tauri 2)
│   ├── Cargo.toml                Crate + deps
│   ├── tauri.conf.json           App/window/bundle config
│   ├── build.rs                  tauri-build
│   ├── capabilities/default.json Tauri permissions for main window
│   ├── icons/                    App icons
│   ├── binaries/                 Gitignored, CI-built sidecar binaries
│   └── src/
│       ├── main.rs               Binary entry
│       ├── lib.rs                App builder, state, command registration
│       ├── commands.rs           Tauri IPC commands + emitted events
│       ├── config.rs             Load/save config YAML (models, safety, user)
│       ├── agent/
│       │   ├── mod.rs            Re-exports
│       │   ├── loop.rs           Agent state machine, observe→plan→act→observe, cancel
│       │   ├── planner.rs        Prompt/context building, history budgeting (stub Phase 1)
│       │   └── memory.rs         Action history + step counting
│       ├── capture/
│       │   ├── mod.rs
│       │   ├── screen.rs         ScreenSource trait + xcap backend (stub)
│       │   ├── encode.rs         Downscale + JPEG encode + token estimate
│       │   ├── audio.rs          cpal mic capture + VAD (stub)
│       │   └── stream.rs         Encoded ring buffer + broadcast
│       ├── act/
│       │   ├── mod.rs
│       │   ├── input.rs          InputSink trait + enigo backend (stub)
│       │   ├── coords.rs         CoordinateMapper: canonical physical px ↔ platform coords
│       │   ├── shell.rs          Process-group shell exec with timeout, encoding, kill
│       │   ├── files.rs          File move/copy/delete/rename
│       │   └── clipboard.rs      Clipboard read/write
│       ├── safety/
│       │   ├── mod.rs            Verdict enum, gate entry
│       │   ├── policy.rs         Rules, shell normalization, level logic
│       │   ├── confirm.rs        Confirmation state machine (countdown, timeout action)
│       │   ├── rate_limit.rs     Action/shell rate limits
│       │   └── audit.rs          Local audit log (0600, redaction, rotation)
│       ├── llm/
│       │   ├── mod.rs            Adapter traits (TurnSession, RealtimeSession, capabilities)
│       │   ├── router.rs         Capability-aware primary/fallback selection
│       │   ├── base.rs           Shared message/tool types
│       │   ├── openai.rs         OpenAI Chat Completions TurnSession (text, JPEG, tools)
│       │   ├── anthropic.rs      Anthropic adapter (stub)
│       │   ├── gemini.rs         Google adapter (stub)
│       │   ├── ollama.rs         Local adapter (stub)
│       │   ├── images.rs         Provider image limits/encoding
│       │   └── stt.rs            whisper-rs / cloud STT (stub)
│       ├── sidecar/
│       │   ├── mod.rs            Supervisor (spawn, heartbeat, restart) — scaffold
│       │   └── rpc.rs            Newline-delimited JSON-RPC client
│       ├── overlay/
│       │   ├── mod.rs
│       │   └── window.rs         Overlay window setup (stub)
│       ├── hotkeys.rs            Global hotkeys/panic (stub via Tauri plugin)
│       └── tests.rs              Integration-ish unit tests for pure modules
├── sidecar/                      Python automation sidecar
│   ├── main.py                   stdin/stdout loop, graceful exit
│   ├── requirements.txt          Python deps (platform markers)
│   ├── requirements-dev.txt      ruff + pytest
│   ├── conftest.py               Adds sidecar/ to sys.path for pytest
│   ├── pyinstaller.spec          single-file build spec (for Tauri externalBin)
│   ├── src/
│   │   ├── __init__.py
│   │   ├── dispatch.py           Handler registry + ThreadPoolExecutor + timeouts
│   │   ├── rpc.py                JSON-RPC error helpers
│   │   ├── uia.py                Windows UIAutomation backend (stub)
│   │   ├── ax.py                 macOS AX backend (stub)
│   │   ├── atspi.py              Linux AT-SPI backend (stub)
│   │   ├── browser.py            Playwright persistent profile / CDP attach (stub)
│   │   └── ocr.py                OCR fallback (stub)
│   └── tests/
│       └── test_dispatch.py      Dispatcher + protocol tests
├── packaging/
│   ├── windows/sign.ps1          Signing helper (placeholder)
│   ├── linux/nfpm.yaml           .deb metadata
│   ├── linux/opendive.desktop    Desktop entry
│   └── macos/
│       ├── Info.plist            Usage descriptions
│       ├── entitlements.plist    Hardened runtime entitlements
│       └── sign_notarize.sh      Sign + notarize script
├── scripts/
│   ├── dev.sh                    Install + run dev
│   ├── build-sidecar.sh          Build sidecar for target triple
│   └── build-all.sh              Build sidecar + Tauri bundles
└── tests/
    ├── integration/              Rust-level fakes and loop tests (see README)
    └── e2e/                      Opt-in real desktop flows (see README)
```

## Data flow (one request)

```
React UI (src/)
  │  invoke("start_task", { task }) / invoke("ping_sidecar")
  ▼
commands.rs  ──▶  agent::loop::start_session()
  │                    │
  │                    ├─ capture::screen::latest_encoded()      (frame)
  │                    ├─ llm::router::select() → adapter          (plan / tool calls)
  │                    ├─ safety::gate()                           (allow/block/confirm)
  │                    ├─ act::input / shell / files               (execute)
  │                    └─ sidecar::rpc::call("uia.find", ...)      (automation)
  │                                 │
  │                                 ▼
  │                           sidecar/main.py → dispatch.py → uia/ax/atspi/browser/ocr
  │  ◀── events: session-status, action, confirm-request, overlay-draw
  ▼
React stores update → components render
```

## "Where to change X"

| I want to… | Files to touch |
|---|---|
| Add a new tool (model-visible action) | `src-tauri/src/agent/` (loop dispatch), `src-tauri/src/llm/base.rs` (schema), `src-tauri/src/act/*` or sidecar, `config/safety.yaml` (policy), `docs/api/tools.md`, tests |
| Add a model provider | `src-tauri/src/llm/<provider>.rs`, `src-tauri/src/llm/mod.rs` trait impl, `src-tauri/src/llm/router.rs`, `config/models.yaml`, `docs/models.md`, fixture tests |
| Change policy / add blocked pattern | `config/safety.yaml`, `src-tauri/src/safety/policy.rs` (+tests), `docs/guides/safety-guide.md` |
| Change confirmation behavior | `src-tauri/src/safety/confirm.rs`, `src/components/ConfirmDialog.tsx`, `config/safety.yaml` (`confirmation.timeout_*`), tests |
| Change audit format/redaction | `src-tauri/src/safety/audit.rs` (+tests), `docs/guides/safety-guide.md` |
| Add/fix coordinate conversion | `src-tauri/src/act/coords.rs` (+tests for mixed DPI), `src/components/Overlay.tsx` (logical mapping) |
| Add a sidecar method | `sidecar/src/dispatch.py` handler table, `sidecar/src/<module>.py`, `src-tauri/src/sidecar/rpc.rs` caller, `docs/api/sidecar.md`, `sidecar/tests/` |
| Add a frontend view/store | `src/components/`, `src/stores/`, `src/App.tsx`; expose data via `src-tauri/src/commands.rs` |
| Add a Tauri IPC command | `src-tauri/src/commands.rs` (fn + `generate_handler!` in `lib.rs`), `docs/api/tauri-commands.md`, frontend `invoke` |
| Change overlay drawing | `src/components/Overlay.tsx`, `src-tauri/src/overlay/` (window attrs, capture exclusion) |
| Change capture/encoding | `src-tauri/src/capture/{screen,encode,stream}.rs`; keep ring encoded + bounded |
| Change installers/packaging | `src-tauri/tauri.conf.json`, `packaging/**`, `scripts/build-sidecar.sh`, `.github/workflows/release.yml` |
| Change CI | `.github/workflows/ci.yml` (must keep 3-OS Rust + Python + frontend jobs) |
| Write user docs | `docs/guides/user-guide.md`, `docs/troubleshooting.md`, `docs/models.md` |

## Config files

| File | Purpose |
|---|---|
| `config/models.yaml` | Logical model profiles, transports (`turn`/`realtime`), capabilities, fallback chain, pricing placeholders |
| `config/safety.yaml` | Blocked patterns, confirm categories, rate limits, confirmation timeout action |
| `~/.opendive/config.yaml` | User runtime config (fps, mouse speed, hotkeys, voice, budget, safety level) |
| `~/.opendive/audit.log` | Local action log (0600, rotation, redacted) |
| `~/.opendive/browser-profile/` | Persistent Playwright browser profile |

## Invariants (don't break these)

1. **Coordinates:** tools and captures use canonical physical pixels; only `act::coords::CoordinateMapper` converts to platform input coords.
2. **Cancellation:** every action and animation checks the cancel token; shell children are killed via process group; the kill switch runs off the agent loop.
3. **No media on disk:** frames/audio live in memory only; audit logs store metadata/redacted text.
4. **Policy before execution:** no executor call bypasses `safety::gate`.
5. **Bounded buffers:** capture ring is bounded and encoded; history is token-budgeted.
6. **Local-only files:** `.brain/` and `.skills/` are never committed.
