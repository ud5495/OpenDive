# Architecture

OpenDive is a Tauri desktop app: a React/TypeScript UI, a Rust core engine, and a Python automation sidecar. Models are pluggable through a normalized adapter layer with two transports.

```
┌───────────────────────────────────────────────────────────────┐
│ UI (React + TS in Tauri webview)                              │
│ Chat │ History │ Settings │ Confirm modal │ Overlay (per-mon) │
└──────────────────────────────┬────────────────────────────────┘
                               │ Tauri commands + events
┌──────────────────────────────▼────────────────────────────────┐
│ Core Engine (Rust)                                            │
│ Agent loop ─ Safety gate ─ Model router/adapters              │
│ Capture (screen+audio) · Input injector + CoordinateMapper    │
│ Shell · Audit · Hotkeys/Kill switch · Sidecar supervisor      │
└──────────────────────────────┬────────────────────────────────┘
                               │ JSON-RPC 2.0 over stdio
┌──────────────────────────────▼────────────────────────────────┐
│ Automation sidecar (Python)                                   │
│ UIA (Win) · AX (mac) · AT-SPI (Linux) · Playwright · OCR      │
└───────────────────────────────────────────────────────────────┘
```

## Transports: turn vs realtime

| Transport | Behavior | Use |
|---|---|---|
| `TurnSession` | One request per loop iteration: latest encoded frame(s) + history + text/transcript + tool schema; streaming response (SSE) with tool-call deltas | Any vision tool-calling API (OpenAI chat/responses, Anthropic, Gemini, Ollama/vLLM) |
| `RealtimeSession` | Persistent bidirectional session (WebSocket) receiving sampled frames and audio chunks while actions run; emits incremental actions | Providers with realtime/live APIs that expose vision + tools |

Adapters advertise capabilities: `vision`, `tools`, `streaming`, `realtime`, `native_audio`. The router prefers realtime when enabled and available, otherwise turn-based. Audio uses native streaming when supported; otherwise STT (local whisper or cloud Whisper) produces partial/final transcripts.

**Planning semantics:** tool-call JSON arguments are fully assembled and validated before dispatch. Partial transcripts can draft a plan, but actions run after end-of-speech unless eager mode is explicitly enabled. Default is one action per plan followed by a fresh observation; UI-mutating batches require validation.

## Observation pipeline

- `xcap` captures frames (DXGI Windows, CoreGraphics/ScreenCaptureKit macOS, XGetImage X11; Wayland portal later).
- One raw frame at a time → downscale to max dimension (default 1280) → JPEG encode → bounded ring buffer of last 10 encoded frames (~1–3 MB).
- Overlay windows are excluded from capture so the model never sees annotations.
- Mic audio via `cpal`; VAD/end-of-speech for STT fallback.
- Cursor: position tracked; composited when platform API exposes cursor bitmap/glyph.

## Action pipeline

1. Model emits tool call → normalized internal action.
2. `CoordinateMapper` converts canonical physical-pixel coordinates to platform input coordinates.
3. `safety::gate` returns `Allow` / `Block` / `Confirm`.
4. Confirmation modal shows countdown. Default (Skydive-style): after 3s without response, action proceeds; **Deny** cancels immediately. Under `strict` (or `timeout_action: deny`), timeout cancels. All outcomes audited.
5. Executor runs the action:
   - input: `enigo` with cancellable cursor animation (`mouse_speed` slow/normal/fast);
   - shell: child process group, timeout, captured output, killed on cancel;
   - sidecar: async JSON-RPC call to UIA/Playwright/OCR;
   - files/clipboard: Rust std / platform APIs.
6. Result plus fresh frame feed the next iteration.

## Interrupt & kill switch

- Cancel token checked before each action and inside animations/IO.
- Kill switch runs on its own listener task: sets cancel token, kills shell process groups, aborts injector loops, dismisses confirmation, notifies UI.
- Triggers: stop button, start/stop hotkey, panic hotkey, `Esc Esc` while active (observed, not swallowed), mouse takeover.
- Takeover detection uses OS raw-input listeners and ignores synthetic/injected events (agent's own input).

## Coordinates

Canonical space = physical pixels in the virtual desktop bounding box, origin top-left of primary monitor. Each monitor has `{id, x, y, w, h, scale_factor, rotation}`. `CoordinateMapper` converts to/from:
- Windows: physical pixels (app Per-Monitor-V2 DPI aware).
- macOS: points (divide by scale factor) with top-left origin.
- Linux X11: root-window pixels; XRandR scaling handled where present.

## Sidecar protocol

Newline-delimited JSON-RPC 2.0 over stdin/stdout; logs to stderr. Dispatcher uses a thread pool with per-method serialization for Playwright/UI automation, request timeouts, and a `sys.ping` heartbeat. Rust supervisor restarts the sidecar with backoff if it crashes.

## Browser control

Single implementation: Python Playwright in the sidecar. Default uses a dedicated persistent profile under `~/.opendive/browser-profile` (mode 0700) so logins persist. Opt-in setting attaches to the user's Chrome launched with `--remote-debugging-port=<random loopback port>`. Chromium is downloaded on first browser use with consent (not bundled).

## Safety model

- Policy levels: `strict`, `normal` (default), `permissive`.
- Shell commands normalized before matching; inline interpreters/obfuscation escalate to confirmation. Policy is heuristic defense-in-depth, not a sandbox.
- Rate limits: actions/min and shell commands/min.
- Audit log at `~/.opendive/audit.log` (0600, rotation, redaction). Every action records metadata; safety triggers additionally record redacted transcript, text screen summary, and full action record — locally only.
- Secure desktops (UAC, macOS secure input) are unreachable by design; failures surface as tool errors.

## Platform support

| Platform | Status |
|---|---|
| Windows 10/11 x64/ARM64 | Primary target |
| macOS 13+ Intel/Apple Silicon | Supported; needs Screen Recording, Accessibility, Microphone permissions |
| Linux x64 X11 | Supported |
| Linux Wayland | Experimental (Phase 5): portal capture/input, overlay limitations |
