# OpenDive — Functional Specification & Project Plan (v0.2, Revised)

An open-source, cross-platform, model-agnostic computer-use agent — a clean-room functional clone of OpenAI Skydive.

> **Revision note (v0.2):** Supersedes `plan.md` v0.1. Fixes all review findings: confirmation-timeout contradiction, frame-ring memory math, default model conflict, duplicate browser implementations, CI/release workflow gaps, coordinate-space specification, kill-switch semantics, policy-bypass overclaims, latency claims separated into local overhead vs. model latency, realistic timeline/binary/memory targets. Aligns feature parity with Skydive's public description (OpenAI, Dec 14, 2026) — including native audio/video streaming to capable models — and adds the full open-source launch workflow (§17).

---

## 0. Summary of Changes from v0.1

| Area | v0.1 issue | v0.2 resolution |
|---|---|---|
| Confirmation timeout | FR-SAFE-04 said auto-execute after 3s; §8.5 said auto-cancel | Skydive-style default: visible countdown pause (3s) then **proceed** if unanswered; `deny` available via config and default under `strict`; user can Deny immediately |
| Frame ring memory | 10 raw `Vec<u8>` frames (~83–330MB) vs <150MB target | Ring stores downscaled/encoded JPEG frames (~100–300KB each); one raw capture frame at a time |
| Default model | `gpt` in config vs "local default" in risks | Default set by user onboarding; no hardcoded stale model IDs; registry is user-editable with capability probing |
| Browser tool | Both Rust CDP and Python Playwright | Playwright sidecar only, persistent profile; optional attach-to-existing-Chrome; Rust CDP removed from scope |
| Audio observation | "stream audio as tokens" vs STT flow | Dual path: native audio streaming where the provider supports it (Skydive parity); STT → transcript fallback for text-only models |
| Realtime video | Claimed continuous streaming universally | Explicit transport split: `RealtimeSession` (persistent audio+video stream) vs `TurnSession` (per-turn latest frame + history) |
| Latency targets | Mixed transport and inference latency | Local overhead targets separated from end-to-end model latency; realistic voice targets |
| Coordinate spaces | Underspecified | Dedicated `CoordinateMapper`, normalized physical-pixel space, per-OS mapping tests |
| Takeover detection | Cursor polling would trigger on agent's own motion | Raw-input tap + synthetic-event tagging; agent events ignored |
| Kill switch | Token check only | Dedicated listener + process-group kill + injector abort |
| Shell safety | Regex patterns presented as blocking | Layered defense-in-depth; documented as heuristic; confirmations + rate limits + audit |
| CI / Release | Broken as written (missing npm build, tauri-cli, sidecar script mismatch, no artifact download, universal sidecar) | Corrected workflows in §10 and §17 |
| Testing | Real E2E on GitHub-hosted runners | Trait-level fakes for unit/integration; real E2E on opt-in/self-hosted runners |
| Timeline | 14 weeks for full scope | ~20–24 weeks for a small team of 2–3; signing/enrollment started in Phase 0 |
| OSS workflow | Only release CI | Full repository governance, CI, templates, labels, branch protection, roles, release flow (§17) |
| Local AI workspace | Not addressed | Added gitignored local-only `.brain/` (brain files) and `.skills/` (skill files) — never uploaded — plus public `docs/codebase-map.md` (which file does what), README install/setup, and CONTRIBUTING join flow (§7.1–7.4, §11) |

---

## 1. Executive Summary

OpenDive is an open-source desktop agent that lets users control their computer through natural language (voice or text), with real-time visual feedback and any AI model backend. It is a functional clone of OpenAI's Skydive (launched Dec 14, 2026, in the macOS ChatGPT desktop app for Pro/Business Premium users), extended to Windows, Linux, and macOS with a bring-your-own-model architecture.

Core value propositions:

- **Speed** — persistent screen/audio streaming to models that support realtime transport; latest-frame streaming for turn-based APIs. Local overhead measured separately from model inference.
- **Model-agnostic** — plug in OpenAI, Anthropic, Google, or local models (Ollama/vLLM), with automatic transport selection (realtime session vs. turn-based chat) and audio strategy (native audio vs. STT).
- **Observable** — live on-screen annotations showing what the agent is doing (highlights, cursor path, text bubbles, drawings).
- **Interruptible** — user always wins: move the mouse, press Esc twice, press the start/stop hotkey, or click the stop button.
- **Safe by default** — pre-action policy gate, Skydive-style confirmation for destructive actions (visible countdown pause, user can deny at any time; `strict` denies on timeout), audit trail, rate limits.
- **Private** — no persistent storage of screen video or microphone audio; audit content retained locally and only as defined in §8.6.
- **Open** — Apache-2.0, plugin architecture for adapters/tools, healthy OSS contribution workflow (§17).

Legal/positioning note: OpenDive is an independent clean-room implementation based on publicly observable behavior and public descriptions. No OpenAI code, assets, icons, branding, or trademarks are used. The name and iconography are original.

---

## 2. Skydive Baseline & Feature Parity Matrix

Source: OpenAI "Meet Skydive" (Dec 14, 2026). Facts captured for parity:

- Availability at launch: ChatGPT desktop app for macOS; Pro users outside EEA/UK/Switzerland and Business Premium globally. Windows "coming soon".
- Input: voice or text; switch freely mid-session. Skydive often **starts working on the first step while the user is still describing the full request**.
- Streaming: live video feed of the entire desktop streamed to the model while actions run; spoken voice is streamed as **audio tokens directly into the model**. Media never stored or retained.
- Overlay: text, drawings, annotations on top of the screen; used for teaching (e.g., circle where to click) and on-screen text responses; users can ask to restyle on-screen text/background colors.
- Interrupt: on-screen stop button, **Esc pressed twice**, or same keyboard shortcut used to start a session. Moving the mouse lets the user take control at any time; user input is prioritized over agent input.
- Mouse speed: customizable — slow for tracking and clicks, fast for maximum speed.
- Safety: real-time safeguards inspect what Skydive is about to say/do and can block or stop an action before it happens. Pauses and asks for review for a few seconds before certain actions (e.g., sending a message, permanently deleting files). On safety concern flags, may retain prompt transcript, text-based screen summary, and action record.
- Model tiers: **Default** (all eligible users) and **Fastest** (Pro 500, higher cost) — analogous to latency/cost profiles.
- Benchmarks: 17× faster (Default) / 26× faster (Fastest) action speed vs. existing ChatGPT computer use with the same model; OSWorld 2.1 ~2 min/task vs. ~11 min before, similar accuracy; median human ~1.6h/task.
- Limitations: still waits for slow apps/websites and app-level rate limits.

| Skydive capability (public description) | OpenDive equivalent | Plan / Notes | Phase |
|---|---|---|---|
| Voice + text input, switch mid-session | Mic capture + text box; native audio adapters + STT fallback | FR-UI-02/03, §8.4 | 3 |
| Live desktop video feed to model during actions | `RealtimeSession` frames at configurable fps; `TurnSession` latest-frame fallback | Continuous parity requires realtime-capable adapter; cost budget enforced | 2 (turn) / 3 (realtime) |
| Voice as audio tokens directly to model | Native audio streaming in realtime adapters | Where supported; otherwise STT transcript | 3 |
| Starts first step while user is still describing | Draft-plan on partial transcript; execution after end-of-speech (configurable eager mode) | Explicit UX semantics; safety gate still applies | 3 |
| Click, type, browse across apps | UIA/AT-SPI/AX + coordinate input injection + Playwright browser tool | Phase 1–2 | 1–2 |
| On-screen overlay: text, drawings, annotations, teaching | Transparent always-on-top click-through overlay (Canvas) | Teaching mode Phase 4; text style customization Phase 4 | 3–4 |
| Mouse-speed customization | `mouse_speed: slow / normal / fast` | Animated cursor interpolation | 3 |
| Takeover by moving mouse | Raw-input detector + synthetic event tagging | §8.3 | 3 |
| Stop: on-screen button, Esc×2, start/stop hotkey | Same, plus configurable panic hotkey | §8.8 | 1 (stop button/hotkey) / 3 (Esc×2 global) |
| Safety review pause before destructive actions | Modal confirm with 3s countdown, then proceeds Skydive-style unless Deny clicked | FR-SAFE-03/04; `strict` denies on timeout | 2 |
| Real-time safety checks | Pre-action policy gate + rate limits | Defense-in-depth, not a sandbox | 1–2 |
| Privacy: no media retention; limited safety records | Ephemeral frame/audio buffers; local audit log policy | §8.6 | 1 |
| Default / Fastest model tiers | Model registry with latency/cost tiers | §9.1 | 2 |
| macOS ChatGPT integration | Standalone app (not embedded) | §6 | 1 |
| Windows / Linux support | Native .msi/.exe, .deb/.AppImage | Linux X11 first; Wayland portal later | 1 / 5 |
| Multi-app workflows in one task | Unified tool executor + history across apps | §8.3 | 2 |

---

## 3. Functional Requirements

### 3.1 User Interaction (FR-UI)

| ID | Requirement |
|---|---|
| FR-UI-01 | User can type a task in natural language |
| FR-UI-02 | User can speak a task (push-to-talk or continuous voice) |
| FR-UI-03 | User can switch between voice and text mid-session |
| FR-UI-04 | Planner can begin drafting the first step from a partial request; by default actions execute only after end-of-speech or explicit commit; an "eager" mode may execute completed, confirmed steps while speech is ongoing |
| FR-UI-05 | User can stop the agent instantly (Esc×2 within 500ms while session active, stop button, configurable panic hotkey) |
| FR-UI-06 | User can take over by moving the mouse or clicking; agent input is cancelled immediately and user input is prioritized |
| FR-UI-07 | Agent pauses and asks for confirmation before destructive actions with a visible countdown (Skydive-style: proceeds when the timer elapses unless the user clicks Deny); dialog shows Allow / Deny / Allow-for-session |
| FR-UI-08 | User can adjust mouse animation speed (slow for tracking, fast for speed) |
| FR-UI-09 | Session history is visible (actions taken, results, timestamps) |
| FR-UI-10 | Settings: model/tier, API key, safety level, voice on/off, capture fps, hotkeys, mouse speed, budget cap |
| FR-UI-11 | In-app onboarding for OS permissions (Screen Recording/Accessibility on macOS, Wayland warning, etc.) |

### 3.2 Observation (FR-OBS)

| ID | Requirement |
|---|---|
| FR-OBS-01 | Capture entire configured display at 5–15 fps continuously (default 10) |
| FR-OBS-02 | Capture active-window focus changes |
| FR-OBS-03 | Track cursor position; composite the system cursor into frames sent to models when required (platform-specific implementation; optional if unavailable) |
| FR-OBS-04 | Capture microphone audio. Providers with native audio input receive streaming audio chunks (realtime audio tokens or provider-equivalent); text-only providers receive STT transcripts (partial + final) from local whisper or cloud Whisper |
| FR-OBS-05 | No frames/audio persisted to disk by default |
| FR-OBS-06 | Ring buffer of last N frames (default 10), stored **encoded and downscaled** for model input |
| FR-OBS-07 | Multi-monitor capture selectable (active/all/configured); multi-monitor *action workflows* are post-1.0 |
| FR-OBS-08 | Screen capture respects DPI scaling via `CoordinateMapper` (§8.8) |
| FR-OBS-09 | Overlay windows are excluded from captured frames so the model never sees its own annotations |

### 3.3 Action (FR-ACT)

| ID | Requirement |
|---|---|
| FR-ACT-01 | Click (left/right/middle, single/double) at coordinates or by UI element |
| FR-ACT-02 | Type text including Unicode (clipboard-paste fallback where synthetic Unicode is unreliable) |
| FR-ACT-03 | Key combos (Ctrl+C, Alt+Tab, etc.) |
| FR-ACT-04 | Scroll (wheel delta, page, element-into-view) |
| FR-ACT-05 | Drag and drop (press → interpolated move → release; cancellable) |
| FR-ACT-06 | Run PowerShell/bash/zsh commands with timeout, captured output, exit code |
| FR-ACT-07 | Browser control via Playwright (goto, click, read DOM, fill forms, wait) |
| FR-ACT-08 | UI Automation control on Win/mac/Linux (list windows, find, invoke, read, set_text, focus) |
| FR-ACT-09 | Wait (fixed ms) and wait-until-condition (element appears, window title matches) |
| FR-ACT-10 | Launch apps via shell or platform launcher |
| FR-ACT-11 | File operations (move, copy, delete) — destructive ops require confirmation |
| FR-ACT-12 | Clipboard read/write (with restore for internal paste fallback) |
| FR-ACT-13 | Unified tool schema covering every FR above (§8.4) |

### 3.4 Planning & Loop (FR-PLAN)

| ID | Requirement |
|---|---|
| FR-PLAN-01 | LLM receives current frame + recent action history + task + available tools + (audio or transcript) |
| FR-PLAN-02 | LLM returns tool call(s) in provider-native structured format, normalized internally |
| FR-PLAN-03 | Streaming: tool calls are dispatched once their arguments are complete; partial transcripts may inform a draft plan but never trigger unconfirmed destructive actions |
| FR-PLAN-04 | Parallel tool calls allowed only for validated non-conflicting, read-only or input-independent batches; destructive/UI-mutating tools run sequentially with re-observation between actions |
| FR-PLAN-05 | Multi-step tasks up to configurable max steps (default 50) |
| FR-PLAN-06 | Recovery: failed action result is returned to the model for retry/alternative |
| FR-PLAN-07 | Model can call `ask_user` for clarification (blocks loop until user answers) |
| FR-PLAN-08 | Model can call `done` with summary (ends session) |
| FR-PLAN-09 | Token/cost accounting per session with configurable budget cap; loop stops on cap |
| FR-PLAN-10 | History truncation + token budgeting (recent actions, screen summary, limited frames) |

### 3.5 Safety (FR-SAFE)

| ID | Requirement |
|---|---|
| FR-SAFE-01 | Policy gate evaluates every action before execution (defense-in-depth, not a security sandbox) |
| FR-SAFE-02 | Known-dangerous shell patterns are blocked or escalated (rm -rf, format, shutdown, reg delete, Remove-Item -Recurse -Force, Clear-RecycleBin, etc.); documented as heuristic — confirmations/rate limits backstop obfuscation |
| FR-SAFE-03 | Destructive actions require confirmation (delete, overwrite, send message/email, purchase, form submit, file move/rename) |
| FR-SAFE-04 | Confirmation dialog shows a visible countdown (default 3s, configurable; 0 waits indefinitely). **Skydive-style default: if the user does not respond, the action proceeds after the pause.** Clicking Deny cancels immediately; Allow proceeds immediately; Allow-session applies to that normalized pattern for the session. `confirmation.timeout_action: deny` is available and is the default under `strict` safety |
| FR-SAFE-05 | User-configurable safety level (strict / normal / permissive) |
| FR-SAFE-06 | All actions logged locally to `~/.opendive/audit.log` (mode 0600, rotation) as metadata; secret-bearing fields redacted |
| FR-SAFE-07 | Safety triggers additionally record action + redacted transcript excerpt + text-based screen summary + full action record (Skydive-aligned), stored locally only |
| FR-SAFE-08 | Agent cannot inject input into OS secure desktops (Windows UAC, macOS secure input) — enforced by the OS; failures are surfaced to the model and user |
| FR-SAFE-09 | Kill switch works even if the agent loop is busy: dedicated listener, cancel token, process-tree kill for shell children, abortable input sequences |
| FR-SAFE-10 | Rate limiting: actions/min and shell commands/min (configurable) |
| FR-SAFE-11 | Browser debugging ports bind loopback only; using an existing browser CDP endpoint requires explicit user opt-in |
| FR-SAFE-12 | Shell tool: interpreters/inline-code execution require confirmation under normal safety; per-session "Allow-always" is scoped to the exact normalized action pattern |

### 3.6 Model Backends (FR-LLM)

| ID | Requirement |
|---|---|
| FR-LLM-01 | Adapter interface for any LLM provider, normalizing messages, images, audio, and tool calls |
| FR-LLM-02 | OpenAI adapter (Responses/Chat Completions + Realtime session where available) |
| FR-LLM-03 | Anthropic (Claude) adapter |
| FR-LLM-04 | Google (Gemini) adapter including native audio/video-capable live transport where available |
| FR-LLM-05 | Local adapter (Ollama/vLLM) with vision models |
| FR-LLM-06 | Model registry (models.yaml) with capabilities discovered/validated at runtime, not just hardcoded names |
| FR-LLM-07 | Streaming responses (SSE or WebSocket/realtime), with tool-call delta assembly |
| FR-LLM-08 | Retry with fallback chain (capability-aware: fallback must support required vision/tools; audio falls back to STT if needed) |
| FR-LLM-09 | Token/cost tracking per session + budget cap with UI warning |
| FR-LLM-10 | API key management (env vars or OS secure store / encrypted at rest) |
| FR-LLM-11 | Image pipeline: downscale to provider limits, JPEG/WebP encode, per-provider token estimation, configurable frame sampling |

### 3.7 Overlay (FR-OVL)

| ID | Requirement |
|---|---|
| FR-OVL-01 | Transparent, always-on-top, focusless, click-through overlay spanning configured monitor(s) |
| FR-OVL-02 | Draw rectangles, circles, arrows, text, freehand strokes |
| FR-OVL-03 | Highlight active element being interacted with |
| FR-OVL-04 | Show agent's cursor path (animated when mouse_speed=slow) |
| FR-OVL-05 | Text response bubbles with configurable color/background (can be changed by user request) |
| FR-OVL-06 | Toggle overlay visibility (hotkey + tray) |
| FR-OVL-07 | Overlay never steals focus from apps; interactive confirmation uses a separate modal window |
| FR-OVL-08 | Overlay excluded from screen capture; gracefully disabled on platforms that don't support it (Wayland) with a user-visible notice |

### 3.8 System Tray (FR-TRAY)

| ID | Requirement |
|---|---|
| FR-TRAY-01 | Tray icon with status (idle / listening / thinking / acting / error) |
| FR-TRAY-02 | Tray menu: start session, stop, settings, view audit log, quit |
| FR-TRAY-03 | Global hotkey to toggle session |
| FR-TRAY-04 | Global panic-stop hotkey (default Ctrl+Shift+Escape or user-set; Esc×2 also supported while session active) |

---

## 4. Non-Functional Requirements

Targets are split into **local overhead** (OpenDive controls) and **end-to-end** (dominated by model/network). Measurements exclude model inference unless stated.

| Category | Requirement | Measurement boundary |
|---|---|---|
| Performance | Frame available → model request sent < 100 ms (default), < 50 ms (fastest local path) | Local only |
| Performance | Input action injected < 30 ms after tool call arrives in Rust core | Local only |
| Performance | End-to-end turn latency reported separately per provider/model; no fixed target beyond "met by frontier realtime APIs" | End-to-end, informational |
| Performance | Voice: end-of-speech → transcript final < 400 ms local/serverless Whisper; end-of-speech → first model token depends on provider (target < 1.5 s with realtime/native audio) | Mixed; documented |
| Performance | Cold startup < 3 s (including sidecar `onedir` launch); main window visible < 2 s | Measured on reference hardware |
| Reliability | 4+ hours continuous session without leaks; frame buffer bounded; cost cap honored | Soak test |
| Reliability | Sidecar crash auto-restarted with backoff; app survives | Supervisor test |
| Reliability | Graceful cancellation: interrupt/kill switch stops actions within 500 ms | Tested |
| Privacy | No screen/audio written to disk except opt-in recording; audit log contains metadata + redacted content; full safety records local only | Code audit + tests |
| Privacy | Cloud data disclosure: frames/audio/transcripts sent to the selected provider are governed by that provider; clearly shown in onboarding | Docs + UI |
| Security | API keys encrypted at rest via OS keychain/secure store or env vars; never logged | Tests |
| Security | Actions pass policy gate; confirmations enforced; shell child process trees killed on cancel | Tests |
| Security | No arbitrary remote code execution endpoints; sidecar RPC over stdio only; plugin loading explicit user opt-in | Threat model |
| Compatibility | Windows 10/11 (x64, ARM64); Ubuntu 22.04+/Debian 12+ (x64) X11 (Wayland experimental in Phase 5); macOS 13+ (Intel + Apple Silicon) | CI smoke + manual matrix |
| Accessibility | Full keyboard navigation in the Tauri UI; overlay not focus-trapping | Audit |
| Internationalization | UTF-8 everywhere; CJK/RTL input and rendering tested | Tests |
| Resource | Idle memory < 200 MB; active streaming (1080p, 10fps encoded ring) < 450 MB | Measured |
| Resource | Installer/artifact size target < 120 MB (Tauri + onedir Python sidecar, excluding optional Chromium download) | Measured; Rust-only sidecar later reduces this |

---

## 5. System Architecture

### 5.1 High-level

```
┌─────────────────────────────────────────────────────────────────────┐
│                        OpenDive App (Tauri 2)                       │
│                                                                     │
│  ┌───────────────────────────────────────────────────────────────┐  │
│  │               UI Layer (React + TS webview)                   │  │
│  │  Chat/Control  │  Overlay (per monitor)  │  Confirm Modal     │  │
│  │  Settings      │  Session History       │  Onboarding        │  │
│  └───────────────────────────┬───────────────────────────────────┘  │
│                              │ Tauri commands + events/channels     │
│  ┌───────────────────────────▼───────────────────────────────────┐  │
│  │                    Core Engine (Rust)                         │  │
│  │  Agent Loop ──┼── Safety Gate ──┼── Model Adapter Router     │  │
│  │       │             │                    │                    │  │
│  │  Capture Engine  Input Injector    LLM Transports             │  │
│  │  (xcap)          (enigo)           • TurnSession (SSE)        │  │
│  │  frame encode →  Coordinate        • RealtimeSession (WS)     │  │
│  │  ring buffer     Mapper            • audio: native|STT        │  │
│  │                                                               │  │
│  │  Audio Capture (cpal) / whisper  │  Shell (process groups)   │  │
│  │  Hotkeys/Kill Switch (global)    │  Audit (local log)        │  │
│  │  Sidecar Supervisor (JSON-RPC)   │  Overlay State            │  │
│  └───────────────────────────┬───────────────────────────────────┘  │
│                              │ JSON-RPC 2.0 over stdio (async, framed)│
│  ┌───────────────────────────▼───────────────────────────────────┐  │
│  │              Automation Sidecar (Python, onedir)              │  │
│  │  Dispatcher (thread pool, timeouts, heartbeat)                │  │
│  │  UIA (Win) │ AX (mac) │ AT-SPI (Linux)                        │  │
│  │  Playwright browser (persistent profile / optional CDP attach)│  │
│  │  OCR fallback (rapidocr/tesseract)                            │  │
│  └───────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
```

### 5.2 Model transport model (key revision)

Skydive streams live video and native audio tokens into the model continuously. Most third-party APIs fall into two classes; OpenDive supports both behind one adapter interface:

| Transport | How it works | Providers (examples) | Parity with Skydive |
|---|---|---|---|
| `TurnSession` | Stateless request per loop iteration: latest encoded frame(s) + history + text/transcript + tool schema. Streaming SSE response for tool-call deltas. | OpenAI Chat/Responses, Anthropic Messages, Gemini generateContent, Ollama/vLLM | Fast turn-based loop; not continuous |
| `RealtimeSession` | Persistent bidirectional session (WebSocket) receiving continuous sampled frames and audio chunks while actions execute; emits incremental tool calls/text. | Providers with realtime/live APIs (e.g., OpenAI Realtime, Gemini Live) where available and enabled | Skydive-style continuous perception |

- Adapter advertises `capabilities: [vision, tools, streaming, realtime, native_audio]`.
- Router selects `RealtimeSession` if supported and enabled; else `TurnSession`.
- Audio: `native_audio` adapters receive streamed audio; otherwise STT transcript path.
- Cost control: frame sampling rate, resolution, and history are configurable; budget cap enforced across both transports.
- `RealtimeSession` is introduced in Phase 3 after the turn-based loop is solid.

### 5.3 Data flow — one turn (TurnSession)

```
User speaks/types "open chrome, go to example.com, scroll down"
  │
  ▼
[Audio capture] ──native audio──▶ RealtimeSession (if available)
  │
  └─▶ [STT partial/final transcript] ─▶ Draft plan (optional, no execution before end-of-speech)
  │
  ▼
[Agent loop iteration]
  ├─ Latest encoded frame (or recent N frames in realtime)
  ├─ Video/audio or transcript per transport
  ├─ Action history (token-budgeted)
  └─ Task + normalized tool schema
  │
  ▼
[Model Router] → capability check → fallback chain if needed
  │
  ▼
[Streamed tool call(s)] → assembler → validation
  │
  ▼
[Safety Gate] per action
  ├─ BLOCK   → audit log + return error to model
  ├─ CONFIRM → modal (Allow/Deny/Allow-session) with countdown → timeout = ALLOW (Skydive-style; deny under strict)
  └─ ALLOW   → proceed
  │
  ▼
[Executor] dispatch by tool type
  ├─ click/type/key/scroll/drag → Input Injector (with CoordinateMapper, cancellable)
  ├─ shell → process group with timeout, kill on cancel
  ├─ browser → sidecar Playwright
  ├─ uia → sidecar UIA/AX/AT-SPI
  ├─ file/clipboard/launch → Rust/platform APIs
  └─ wait → tokio timer (cancel-aware)
  │
  ▼
[Result] → history → next loop iteration (re-observe screen by default)
  │
  ▼
[Overlay] annotations drawn as action executes (excluded from capture)
  │
  ▼
Loop ends on: done | user interrupt | error threshold | max steps | budget cap
```

### 5.4 Planning semantics (resolves FR-UI-04 / FR-PLAN-03/04)

- **Tool-call streaming:** provider deltas are assembled into complete JSON arguments before schema validation and dispatch. A tool call is never executed from partial arguments.
- **Early start:** with streaming STT, partial transcripts feed a *draft plan* request; by default the executor waits for end-of-speech (or explicit user commit) before running steps. Configurable `eager_execution: true` allows executing completed, policy-allowed steps while speech continues; destructive actions still require confirmation.
- **Stale-frame guard:** default `actions_per_plan = 1` followed by re-observation. Multi-action plans execute sequentially only when marked non-conflicting/independent, with a fresh frame capture between coherent UI mutations. Parallel tool calls are restricted to safe read-only/most-independent calls (e.g., read window list + OCR) and are gated by policy.
- **Realtime sessions:** model may issue actions while receiving the live stream; every action still passes the safety gate and the cancel check.

---

## 6. Technology Stack (final, no duplicates)

| Layer | Choice | Rationale |
|---|---|---|
| App shell | Tauri 2.x | Small binaries, native installers, web UI |
| Frontend | React + TypeScript + Vite | Fast iteration, chat/overlay UI |
| Core engine | Rust (tokio) | Capture, input, streaming, cancellation |
| Automation sidecar | Python 3.11+ | Mature UIA/AT-SPI/AX + Playwright libs |
| Sidecar packaging | PyInstaller `--onedir` (per-arch) | Faster startup than onedir vs onefile extraction; fewer AV issues; pyinstaller can't cross-compile so build per OS/arch |
| Screen capture | `xcap` (DXGI/Quartz/X11) | Cross-platform, fast; Wayland via portal later |
| Frame encoding | `image` crate JPEG/WebP + downscale | Model-ready encoded ring buffer |
| Input injection | `enigo` | Cross-platform mouse/keyboard |
| Coordinate mapping | Custom `CoordinateMapper` module | DPI, multi-monitor, per-OS spaces |
| Global hotkeys | Tauri `global-shortcut` plugin + platform raw-input tap for takeover/Esc×2 | No root-required `/dev/input` dependency; rdev dropped |
| Audio capture | `cpal` | Cross-platform mic stream |
| STT fallback | `whisper-rs` (local) or cloud Whisper | Privacy/cost option; partial+final transcripts |
| LLM client | `reqwest` + SSE; WebSocket client for realtime APIs | Streaming |
| UI Automation | Python `uiautomation` (Win), PyObjC ApplicationServices (mac), `pyatspi` (Linux) | Mature per-OS libraries |
| Browser | Python Playwright (sidecar) | One implementation; persistent profile; CDP attach optional |
| OCR fallback | `rapidocr` (or `pytesseract`) | Accessibility-tree-free apps |
| Config | YAML (`config/*.yaml`) + user `~/.opendive/config.yaml` | Human-editable |
| Secure secrets | OS keychain via Tauri stronghold/keyring plugin | FR-LLM-10 |
| License | Apache-2.0 | Permissive + patent grant |

---

## 7. Repository Structure

### 7.1 Public vs. local-only (never pushed to GitHub)

| Scope | Location | Goes to GitHub? |
|---|---|---|
| Project code | `src-tauri/`, `src/`, `sidecar/`, `config/`, `packaging/`, `scripts/`, `tests/` | ✅ Yes |
| Storefront & community docs | `README.md`, `LICENSE`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `CHANGELOG.md`, `MAINTAINERS.md` | ✅ Yes |
| Public docs (install/setup, how files work) | `docs/**`, `.github/ISSUE_TEMPLATE/**`, `.github/pull_request_template.md`, `.github/workflows/**` | ✅ Yes |
| **Brain files** (AI/maintainer working memory) | `.brain/**` | ❌ No — gitignored, local only |
| **Skills files** (local AI/developer skill instructions) | `.skills/**` | ❌ No — gitignored, local only |
| Tool-specific local config | `.opencode/`, `.claude/`, `.cursor/` | ❌ No — gitignored |
| Build artifacts & secrets | `target/`, `node_modules/`, `dist/`, `src-tauri/binaries/`, `.env`, `*.pem`, API keys | ❌ No — gitignored |
| User runtime data | `~/.opendive/` (config, browser profile, audit log) | ❌ No — outside repo |

`.gitignore` (public) must include at least:

```
# local AI workspace — never commit
.brain/
.skills/
.opencode/
.claude/
.cursor/

# build artifacts
target/
node_modules/
dist/
src-tauri/binaries/

# secrets & local env
.env
.env.*
*.pem
*.key
src-tauri/*.p12
```

### 7.2 Local-only brain files (`.brain/`) — big-project working memory

These are never uploaded; they give the maintainer/AI agent persistent project understanding across sessions.

```
.brain/                          # LOCAL ONLY (gitignored)
├── AGENTS.md                    # operating rules for any AI agent working here:
│                                #   don't commit .brain/.skills/secrets, safety rules,
│                                #   required checks before PR, where to log decisions
├── PROJECT.md                   # vision, scope, current phase, active milestone, status
├── ARCHITECTURE.md              # distilled architecture + invariants (coords physical px,
│                                #   cancel token everywhere, turn vs realtime transport, etc.)
├── DECISIONS.md                 # ADR-lite log: date, decision, alternatives, why
├── TASKS.md                     # current work queue, in-progress items, blocked items
├── PROGRESS.md                  # phase checklist mirror, session log, links to PRs/issues
├── GLOSSARY.md                  # Skydive parity terms, tool names, transport terms
├── CODEBASE_MAP.md              # internal, more granular copy of public docs/codebase-map.md
└── REVIEW_NOTES.md              # running review findings / security notes to address
```

Rules for brain files:
- Updated after every work session; concise, structured, no secrets, no user screen data.
- Never referenced as a requirement source in public issues/PRs without copying the needed content into public docs/issue.
- If a brain file contains content useful to contributors, promote a sanitized version to `docs/` (public) rather than committing `.brain/`.

### 7.3 Local-only skills files (`.skills/`) — reusable workflows

Each skill is a folder with a `SKILL.md` (name, description, when to use, steps, checklists, commands). Never uploaded. Planned skills:

```
.skills/                         # LOCAL ONLY (gitignored)
├── opendive-dev/SKILL.md        # setup, build, run, test, repo conventions, common pitfalls
├── sidecar-dev/SKILL.md         # JSON-RPC dispatcher, concurrency, timeouts, Playwright, UIA
├── safety-review/SKILL.md       # checklist for any policy/confirmation/audit change;
│                                #   regression tests required; threat-model notes
├── capture-input/SKILL.md       # xcap/enigo, coordinate mapper, DPI fixtures, takeover detection
├── frontend-ui/SKILL.md         # React/Tauri IPC events, overlay canvas, confirm modal
└── release-engineer/SKILL.md    # version bump, CHANGELOG, tag, signed builds, notarization, rollback
```

Minimum content of `.skills/opendive-dev/SKILL.md`: dev environment commands, where each component lives (points to `docs/codebase-map.md`), test commands (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `ruff check sidecar/`, `pytest sidecar/`, `npm run lint`, `npm test`), commit convention, and "never touch `.brain/`/`.skills/` in commits".

### 7.4 Public repository tree

```
opendive/
├── README.md                    # pitch, demo GIF, quickstart+install, docs links, Contributing link
├── LICENSE                      # Apache-2.0
├── CONTRIBUTING.md              # how to join, setup, style, commit/PR rules, claim issues
├── CODE_OF_CONDUCT.md           # Contributor Covenant 2.1
├── SECURITY.md
├── CHANGELOG.md                 # Keep a Changelog
├── MAINTAINERS.md               # roles/owners
├── .gitignore                   # target/, node_modules/, *.exe, .env, API keys, artifacts, .brain/, .skills/
├── .brain/                      # LOCAL ONLY — gitignored, never pushed (see §7.2)
├── .skills/                     # LOCAL ONLY — gitignored, never pushed (see §7.3)
├── .github/
│   ├── ISSUE_TEMPLATE/
│   │   ├── bug_report.yml
│   │   ├── feature_request.yml
│   │   └── config.yml           # link to Discussions
│   ├── pull_request_template.md
│   ├── labels.yml               # label sync config (gh CLI or action)
│   └── workflows/
│       ├── ci.yml               # fmt, clippy, cargo test, ruff, pytest, frontend lint/test/build
│       ├── release.yml          # tag → build sidecar+Tauri 3 OSes → GitHub Release
│       └── sidecar-build.yml    # optional standalone sidecar builds
├── docs/
│   ├── architecture.md
│   ├── codebase-map.md          # WHICH FILE DOES WHAT — entry points, module map, data flow
│   ├── api/
│   │   ├── sidecar.md
│   │   ├── tauri-commands.md
│   │   └── tools.md
│   ├── guides/
│   │   ├── user-guide.md        # install, first run, permissions, usage, uninstall
│   │   ├── developer-guide.md   # dev install/setup, run dev, test, build, package
│   │   ├── plugin-guide.md
│   │   └── safety-guide.md
│   ├── models.md
│   └── troubleshooting.md
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   ├── icons/
│   ├── binaries/                # gitignored, CI-built sidecars: opendive-sidecar-<target-triple>
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── commands.rs          # Tauri IPC commands + events
│       ├── agent/
│       │   ├── mod.rs
│       │   ├── loop.rs          # core loop + state machine + cancel
│       │   ├── planner.rs       # prompt/context building, history budgeting, draft plan
│       │   └── memory.rs        # action history, screen summary, cost tracking
│       ├── capture/
│       │   ├── mod.rs
│       │   ├── screen.rs        # xcap wrapper, cursor compositing
│       │   ├── encode.rs        # downscale + JPEG/WebP, token estimation
│       │   ├── audio.rs         # cpal wrapper, VAD/end-of-speech
│       │   └── stream.rs        # encoded ring buffer + broadcast
│       ├── act/
│       │   ├── mod.rs
│       │   ├── input.rs         # enigo wrapper, animation, synthetic-event tagging
│       │   ├── coords.rs        # CoordinateMapper (physical/logical/monitor/DPI)
│       │   ├── shell.rs         # process group, timeout, encoding, kill
│       │   ├── files.rs         # file ops
│       │   └── clipboard.rs
│       ├── safety/
│       │   ├── mod.rs
│       │   ├── policy.rs        # rules + shell normalization
│       │   ├── confirm.rs       # confirmation state machine (countdown; Skydive-style allow / strict deny on timeout)
│       │   ├── rate_limit.rs
│       │   └── audit.rs         # 0600 log, rotation, redaction
│       ├── llm/
│       │   ├── mod.rs
│       │   ├── router.rs        # capability-aware fallback
│       │   ├── base.rs          # traits: TurnSession, RealtimeSession, capabilities
│       │   ├── openai.rs
│       │   ├── anthropic.rs
│       │   ├── gemini.rs
│       │   ├── ollama.rs
│       │   ├── images.rs        # provider image limits/encoding
│       │   └── stt.rs           # whisper-rs / cloud STT
│       ├── sidecar/
│       │   ├── mod.rs           # supervisor: spawn, heartbeat, restart, pending calls
│       │   └── rpc.rs           # async JSON-RPC client
│       ├── overlay/
│       │   ├── mod.rs
│       │   └── window.rs        # per-monitor overlay config, click-through, capture exclusion
│       ├── hotkeys.rs           # global shortcuts + raw input tap (takeover/Esc×2)
│       └── config.rs
├── src/                         # web UI
│   ├── main.tsx
│   ├── App.tsx
│   ├── components/
│   │   ├── ChatPanel.tsx
│   │   ├── Overlay.tsx
│   │   ├── StatusBar.tsx
│   │   ├── ConfirmDialog.tsx
│   │   ├── SettingsPanel.tsx
│   │   ├── HistoryPanel.tsx
│   │   └── Onboarding.tsx
│   ├── stores/ (session, settings, actions)
│   └── styles/
├── sidecar/
│   ├── main.py                  # async JSON-RPC dispatcher (thread pool, timeouts, heartbeat)
│   ├── requirements.txt
│   ├── pyinstaller.spec         # onedir
│   └── src/
│       ├── rpc.py
│       ├── dispatch.py
│       ├── uia.py / ax.py / atspi.py
│       ├── browser.py           # Playwright persistent context / optional CDP attach
│       └── ocr.py
├── config/
│   ├── models.yaml
│   └── safety.yaml
├── packaging/
│   ├── windows/                 # wix/nsis via Tauri; signing scripts
│   ├── linux/
│   │   ├── nfpm.yaml
│   │   └── opendive.desktop
│   └── macos/
│       ├── Info.plist
│       ├── entitlements.plist
│       └── sign_notarize.sh
├── scripts/
│   ├── dev.sh
│   ├── build-sidecar.sh         # single script name (replaces .py reference)
│   └── build-all.sh
└── tests/
    ├── integration/             # fake ScreenSource/InputSink/LLM adapters
    └── e2e/                     # opt-in real-desktop flows
```

---

## 8. Core Components — Detailed Spec

### 8.1 Capture Engine (`src-tauri/src/capture/`)

Responsibilities: continuous screen + audio sampling, encoded ring buffer, no disk persistence.

```rust
pub struct RawFrame { pub data: Arc<Vec<u8>>, pub width: u32, pub height: u32, pub ts: u64, pub monitor: u32 }
pub struct EncodedFrame { pub jpeg: Arc<Vec<u8>>, pub width: u32, pub height: u32, pub ts: u64, pub monitor: u32 }

pub trait ScreenSource {
    fn start(&mut self, fps: u32) -> Result<()>;
    fn latest_encoded(&self) -> Option<EncodedFrame>;
    fn subscribe(&self) -> broadcast::Receiver<EncodedFrame>;
    fn stop(&mut self);
}
```

- Capture at 10 fps default (5–15 allowed). One raw capture buffer alive; downscale to model max dimension (default 1280 long edge) and JPEG-encode (quality ~75–85 configurable) asynchronously off the capture thread.
- Ring buffer holds last N=10 **encoded** frames (~0.1–0.3 MB each → ~1–3 MB total).
- Backpressure: drop oldest/never queue unbounded.
- Optional multi-frame burst for realtime transport; configurable sampler.
- No disk writes unless user enables recording (explicit, warned).
- Cursor compositing: draw OS cursor bitmap at cursor position if platform API exposes it; otherwise draw synthetic cursor glyph at tracked position when agent is acting; if unavailable, skip and document.
- Overlay excludes itself from capture (platform APIs: `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` on Windows, `NSWindow.sharingType = .none` on macOS; X11 best-effort/compositing check).

Platform specifics:

| OS | Backend | Notes |
|---|---|---|
| Windows | xcap → DXGI Desktop Duplication | Fast, no elevation; supports cursor/compositing hooks |
| macOS | xcap → CoreGraphics/ScreenCaptureKit | Screen Recording permission onboarding; Retina scaling handled by mapper |
| Linux X11 | xcap → XGetImage | Fast enough |
| Linux Wayland | xdg-desktop-portal (PipeWire) | Phase 5 experimental; portal consent; overlay/input restrictions |

### 8.2 Input Injector (`src-tauri/src/act/input.rs`)

```rust
pub trait InputSink {
    fn click(&mut self, p: Point, button: Button, count: u8) -> Result<()>;
    fn type_text(&mut self, text: &str) -> Result<()>;
    fn key_combo(&mut self, keys: &[Key]) -> Result<()>;
    fn scroll(&mut self, p: Point, dy: i32, dx: i32) -> Result<()>;
    fn drag(&mut self, from: Point, to: Point, duration_ms: u64) -> Result<()>;
    fn cursor_pos(&self) -> Result<Point>;
}
```

- `enigo` on all platforms. macOS requires Accessibility permission (onboarding). Linux X11 uses XTest; Wayland input injection limited/unsupported until portal RemoteDesktop in Phase 5.
- **All methods accept coordinates in the normalized physical-pixel space** and convert via `CoordinateMapper` before injection.
- **Cancellable:** every loop/animation checks the cancel token; interrupt aborts mid-drag or mid-typing.
- **Synthetic event tagging:** injected events are flagged/recorded with timestamps; takeover detector ignores them.
- **Mouse animation:** `mouse_speed=slow` interpolates cursor over ~200–300 ms with easing + overlay path; `normal` ~80–120 ms; `fast` instant teleport. Drag uses the same interpolation.
- **Unicode:** try enigo Unicode typing; if unreliable on a platform/target, fallback = save clipboard → set clipboard to text → send paste combo → restore clipboard (cancellable, async).

### 8.3 Agent Loop (`src-tauri/src/agent/loop.rs`)

States:

```
IDLE → LISTENING → PLANNING → ACTING → OBSERVING → PLANNING → ...
                      ↘ CONFIRMING
                      ↘ INTERRUPTED (terminal for session)
                      ↘ ERROR_RECOVERING
                      ↘ DONE
```

Pseudo-code (revised semantics):

```rust
async fn agent_loop(mut ctx: AgentCtx) -> Result<()> {
    let mut history = History::new(ctx.config.max_steps);
    loop {
        if ctx.cancel.is_cancelled() { break; }

        // 1. OBSERVE (non-blocking; session transport may already be streaming)
        let observation = ctx.observe().await?; // latest frame(s) + audio/transcript + focus

        // 2. PLAN (streaming; tool calls assembled before dispatch)
        let plan = ctx.planner.stream(observation, &history, &ctx.tools).await?;

        // 3. Execute streamed actions as they complete
        for action in plan.actions {
            if ctx.cancel.is_cancelled() || ctx.user_took_over() { return Ok(()); }

            match ctx.safety.check(&action).await {
                Verdict::Block(reason)      => history.push(Blocked(action, reason)),
                Verdict::Confirm(reason)    => {
                    // Skydive-style: countdown then proceed unless Deny clicked.
                    // Under safety_level == Strict, timeout resolves to Deny instead.
                    match ctx.confirm(&action, reason).await? {
                        Choice::Allow | Choice::AllowSession | Choice::TimeoutAllow => {}
                        Choice::Deny | Choice::TimeoutDeny => { history.push(Denied(action)); continue; }
                    }
                }
                Verdict::Allow => {}
            }

            ctx.rate_limiter.acquire(&action).await?;
            let result = ctx.executor.run(&action).await?; // cancellable, process-group aware
            ctx.overlay.show_action(&action, &result);
            ctx.audit.record(&action, &result);
            history.push(ActionRecord { action, result });
            ctx.cost.account(&plan.usage);

            if ctx.cost.over_budget() { break; }

            // Default: re-observe before the next UI-mutating action unless the plan
            // declared a validated non-conflicting batch.
            if action.mutates_ui() && !plan.allows_batch_continuation(&action) {
                break; // back to OBSERVE
            }
        }

        if plan.is_done() { break; }
        if history.step_count() > ctx.config.max_steps { break; }
    }
    Ok(())
}
```

Key details:

- Cancellation token checked before every action and inside every animation/IO loop.
- **Takeover detection:** OS raw-input listener tracks non-synthetic mouse movement/buttons. Movement > threshold (e.g., 8 px) or any click/keyboard from user while agent active → cancel agent input immediately, mark session interrupted (user may resume via hotkey). Requires per-OS implementation:
  - Windows: low-level mouse hook (`WH_MOUSE_LL`) filtering injected flag (`LLMHF_INJECTED`) or timestamp windows.
  - macOS: `CGEventTap` on listen-only, compare event source PID / use injected flag via event source.
  - Linux X11: XInput2 raw events + XTEST detection (best effort via timing/position delta vs. agent injections).
  - Wayland: not supported initially.
- **Parallel calls:** only a validated read-only batch may run concurrently; UI-mutating calls are serialized.
- **Draft planning:** partial STT transcript may start an LLM request in draft mode; no execution until final transcript (unless eager mode enabled).
- Max steps default 50 (counts executor steps, not blocked actions).
- Overlay state is driven from loop events; confirms use separate modal window.

### 8.4 Planner & Tool Schema (`src-tauri/src/agent/planner.rs`)

Prompt structure (TurnSession):

```
System:
  You are OpenDive, a computer control agent. You see the user's screen and can act
  on their behalf. Prefer UI Automation elements over coordinate clicks. Never perform
  destructive actions without user confirmation. Use wait_until for slow apps.

  Available tools: [JSON schema]
  Output rules: [provider-native tool call format; one action unless batch is independent]

Context:
  Task: "<task>"
  Recent actions: [last K, token-budgeted, with results]
  Screen summary (text): "<optional cumulative summary>"
  Current screen: [downscaled JPEG image]
  Audio/Transcript: "<partial or final>" (or native audio stream in RealtimeSession)
```

Normalized tool schema (covers all FR-ACT/FR-PLAN tools):

```json
{
  "tools": [
    {"name": "click", "params": {"x": "int", "y": "int", "button": "left|right|middle", "count": "1|2"}, "mutates_ui": true},
    {"name": "click_element", "params": {"role": "string", "name": "string", "window": "string", "index": "int?"}, "mutates_ui": true},
    {"name": "drag", "params": {"from_x": "int", "from_y": "int", "to_x": "int", "to_y": "int", "duration_ms": "int?"}, "mutates_ui": true},
    {"name": "type", "params": {"text": "string"}, "mutates_ui": true},
    {"name": "key", "params": {"combo": "string"}, "mutates_ui": true},
    {"name": "scroll", "params": {"x": "int", "y": "int", "dy": "int", "dx": "int?"}, "mutates_ui": true},
    {"name": "scroll_element", "params": {"role": "string", "name": "string", "window": "string"}, "mutates_ui": true},
    {"name": "launch_app", "params": {"app": "string", "args": "[string]?"}, "mutates_ui": true},
    {"name": "shell", "params": {"command": "string", "shell": "powershell|bash|zsh", "timeout_ms": "int?"}, "mutates_ui": false},
    {"name": "browser", "params": {"action": "goto|click|read|fill|wait|eval_read", "url": "string?", "selector": "string?", "value": "string?", "timeout_ms": "int?"}, "mutates_ui": true},
    {"name": "uia", "params": {"action": "list_windows|find|invoke|read|set_text|focus", "window": "string?", "role": "string?", "name": "string?", "element_id": "string?", "text": "string?"}, "mutates_ui": true},
    {"name": "file", "params": {"action": "move|copy|delete|rename", "src": "string", "dst": "string?"}, "mutates_ui": false},
    {"name": "clipboard", "params": {"action": "read|write", "text": "string?"}, "mutates_ui": false},
    {"name": "wait", "params": {"ms": "int"}, "mutates_ui": false},
    {"name": "wait_until", "params": {"condition": "element|window_title|text", "role": "string?", "name": "string?", "window": "string?", "value": "string?", "timeout_ms": "int?"}, "mutates_ui": false},
    {"name": "ocr", "params": {"x": "int", "y": "int", "w": "int", "h": "int"}, "mutates_ui": false},
    {"name": "ask_user", "params": {"question": "string"}, "mutates_ui": false},
    {"name": "done", "params": {"summary": "string"}, "mutates_ui": false}
  ]
}
```

- Internal normalized representation maps provider tool-call formats; safety policy tags map to tool+params.
- Image limits per provider applied in `llm/images.rs` (e.g., downscale to provider max dimension; encode; report estimated image tokens).
- History: keep recent actions full, summarize older ones; default last 20 actions; bounded by token budget.
- `ask_user` pauses loop, shows input in UI, resumes with answer in tool result.
- `done` records summary and ends session.

Model router (`llm/router.rs`):

- Looks up logical model + tier (`default`, `fastest`) in `models.yaml`; resolves provider/model at runtime; capability probe/health check on first use.
- Tries primary; on error/timeout/capability mismatch, tries next compatible fallback.
- Tracks tokens, image tokens, latency, cost per call; enforces session budget.
- Chooses transport: `RealtimeSession` if adapter supports and enabled, else `TurnSession`; audio native vs STT based on capability.

### 8.5 Safety Gate (`src-tauri/src/safety/`)

Safety levels:

| Level | Behavior |
|---|---|
| strict | Confirm every shell, browser form submit, file op, type, launch_app. Block rm/del/format/shutdown/recycle patterns. Confirmations **deny on timeout** (no auto-proceed). |
| normal (default) | Block high-risk patterns; confirm destructive ops, inline interpreter code, sends, purchases, submits; allow reads/navigation/clicks. Confirmations use Skydive-style countdown pause then proceed if unanswered. |
| permissive | Allow most actions; hard-blocked patterns still blocked; rate limits remain. |

Rules (`config/safety.yaml`):

```yaml
blocked_patterns:
  - args: ["rm", "-rf", "/"]
  - args: ["format"]
  - args: ["shutdown", "/s"]
  - regex: "Remove-Item.*-Recurse.*-Force"
  - args: ["reg", "delete"]
  - args: ["Clear-RecycleBin"]
  - args: ["mkfs"]
  - regex: "(?i)(curl|wget).*\\|.*(sh|bash|powershell)"   # download-and-execute

confirm_actions:
  shell: ["rm", "del", "rmdir", "Remove-Item", "shutdown", "format", "reg", "cmd /c", "powershell -enc", "python -c", "node -e", "bash -c"]
  browser: ["submit_form", "purchase", "send_message"]
  file: ["delete", "move", "rename", "overwrite"]
  app: ["send_message", "send_email"]
  stdin: ["inline_code"]

rate_limit:
  actions_per_minute: 120
  max_shell_commands_per_minute: 30

confirmation:
  timeout_seconds: 3           # 0 = wait indefinitely
  timeout_action: allow        # allow = Skydive-style pause-then-proceed (default in normal/permissive)
                               # deny  = auto-cancel on timeout (default under strict)
```

Policy engine behavior:

- Shell commands are **normalized** before matching: trim, resolve common aliases/encodings, tokenize args; detect `-c`/`-enc` inline code, base64/hex obfuscation, script-file execution, pipes to shells; inline-execution escalates to confirmation under normal.
- **Documented limitation:** regex/heuristic matching is bypassable by a determined model or adversarial prompt injection; hence every shell execution is audited, rate-limited, and destructive categories are confirmed. Optionally, a stricter mode lets users allowlist executable basenames.
- Confirmation UX: modal (separate focusable Tauri window, does not block the countdown): "Agent wants to run: `<summary>`" with Allow / Deny / Allow always this session (scoped to exact normalized pattern). Visible countdown. Default (`normal`/`permissive`): on timeout the action proceeds after the pause unless Deny is clicked (Skydive-style). Under `strict` (or `timeout_action: deny`): timeout cancels the action. Deny always cancels immediately. All confirmations logged.
- Audit log (`~/.opendive/audit.log`, mode 0600, rotation at 5MB × 5):
  - Every action: timestamp, action name, params with secrets redacted (typed text redacted to length/hash unless safety-triggered detail needed; shell command shown except detected secret patterns), verdict, result.
  - Safety triggers additionally record: action, redacted transcript excerpt, text-based screen summary, full action record — mirroring Skydive's retention policy but stored locally.
  - Redaction covers API-key-like strings, passwords typed, clipboard contents unless explicitly read as tool result needing display.
- Rate limiter: token bucket per action class; rejections returned to model as tool errors.
- Kill switch: independent OS event listener thread sets `CancellationToken`; executor kills shell process groups (`setsid`/Job Objects) and aborts injector loops; UI shows STOPPED immediately.
- Secure desktops: injection simply fails/blocks (OS-enforced); result surfaces error to model; no bypass attempts.

### 8.6 Automation Sidecar (`sidecar/`)

Protocol: JSON-RPC 2.0 over stdio, newline-delimited JSON. Logs go to stderr only.

- **Concurrency:** dispatcher reads requests and runs handlers in a thread pool (size configurable, default 4; per-method locks for Playwright and UI automation serialization where needed). Responses may return out of order by id.
- **Cancellation/timeouts:** each request carries optional `timeout_ms`; Rust cancels by sending `$/cancel` notification; sidecar aborts where possible; Playwright calls respect timeout and are serialized.
- **Heartbeat:** `sys.ping` every 10s; Rust supervisor restarts sidecar with exponential backoff (max 3 rapid restarts then surface error to user), cleans up pending requests, and re-initializes UIA state.
- **Sidecar crash isolation:** app keeps running; UI shows degraded status; browser/automation tools return errors to model.

Request/response:

```json
{"jsonrpc": "2.0", "id": 1, "method": "uia.find", "params": {"window": "Chrome", "role": "button", "name": "Submit"}}
{"jsonrpc": "2.0", "id": 1, "result": {"found": true, "x": 400, "y": 300, "rect": [380, 280, 420, 320]}}
```

Methods:

| Method | Params | Returns | Platform |
|---|---|---|---|
| sys.ping | — | pong | all |
| uia.list_windows | — | windows list | Win/mac/Linux |
| uia.find | window, role, name | element + rect + id | Win/mac/Linux |
| uia.invoke | element_id | ok/fail | Win/mac/Linux |
| uia.read | element_id | text value | Win/mac/Linux |
| uia.set_text | element_id, text | ok/fail | Win/mac/Linux |
| uia.focus | element_id | ok/fail | Win/mac/Linux |
| browser.goto/click/read/fill/wait | url/selector/value/timeout | result | all (Playwright) |
| ocr.read | x, y, w, h | text | all (fallback) |

Browser decision (final):

- **Playwright sidecar only.** Remove `act/browser.rs`.
- Default: Playwright launches system Chrome/Chromium (or bundled download on first use) with a dedicated persistent profile at `~/.opendive/browser-profile` (0700) so logins persist across sessions.
- Optional user setting: "Use my existing Chrome session" — requires launching Chrome with `--remote-debugging-port=<random loopback port>` (Chrome can't add it to an already-running instance). UI explains and offers a helper to restart Chrome with the flag. Only allowed with explicit opt-in (FR-SAFE-11). Playwright connects over CDP to that endpoint.
- Do not bundle Chromium in installer; download on first browser-tool use with user consent (keeps installer < 120 MB).

Cross-platform UIA sketch:

```python
# sidecar/src/uia.py
def list_windows():
    if sys.platform == "win32":
        import uiautomation as auto
        return [{"title": w.Name, "handle": w.NativeWindowHandle}
                for w in auto.GetRootControl().GetChildren()]
    elif sys.platform == "darwin":
        from ApplicationServices import ...
    else:
        import pyatspi
        ...
```

### 8.7 Overlay (`src/components/Overlay.tsx` + `src-tauri/src/overlay/`)

- One Tauri window per monitor: transparent, frameless, always-on-top, skip-taskbar, non-focusable (`focus: false`, `accept_first_mouse: false`), click-through (`ignore_cursor_events(true)`), `visible_on_all_workspaces` where supported.
- macOS: panel at high window level to appear over full-screen apps; `NSWindow.sharingType = .none`; Linux X11 requires compositor; Wayland: disabled with user notice.
- Canvas 2D rendering: highlight rects, circles, arrows, text bubbles, freehand strokes, animated cursor path (tied to mouse_speed). DPR-aware scaling via `CoordinateMapper` logical↔physical conversions.
- Interactive confirmation is a separate modal window (focusable, not click-through).
- Overlay hidden from capture via OS exclusion APIs.
- State fed by loop events (action highlight start/end, annotation commands, bubble text). Auto fade-out after action completion configurable.

### 8.8 Coordinate Mapper (`src-tauri/src/act/coords.rs`)

- Canonical space: **physical pixels** within a virtual desktop bounding box, origin = top-left of primary monitor; each monitor has `{id, x, y, w, h, scale_factor, rotation}`.
- Capture frames carry monitor id + physical size; all model tool coordinates use this canonical space; overlay maps canonical → logical window coordinates (divide by scale factor).
- Injection conversion:
  - Windows: app is Per-Monitor-V2 DPI aware; enigo coordinates are physical pixels in virtual screen space (verify with tests on mixed-DPI multi-monitor).
  - macOS: CGEvent coordinates are in points with origin top-left of primary display; divide canonical physical by scale factor (account for Retina 2x); secondary monitors may have different scale factors.
  - Linux X11: coordinates generally pixels in root window; handle XRandR scale factors where present.
- Unit tests cover: single 1080p@1x, 4K@2x, mixed-DPI dual monitor with vertical offset, negative-coordinate monitor layouts.

### 8.9 System Tray, Hotkeys & Kill Switch

- Tray icon states: idle (grey), listening (green pulse), thinking (amber), acting (blue), error (red). Menu: Start session, Stop, Settings, View audit log, Quit.
- Global hotkeys via Tauri `global-shortcut` plugin (configurable):
  - `Ctrl+Shift+Space` (configurable) — start/stop session (same shortcut starts and stops, Skydive-style).
  - `Ctrl+Shift+Escape` (configurable) — panic stop.
  - `Ctrl+Shift+O` — toggle overlay.
- `Esc Esc` within 500 ms while a session is active → stop (observed via raw-input listener; does not swallow the first Esc). Only registered while session active; documented conflict caveat (games/vim may see double Esc before stop).
- Panic path runs on a dedicated thread/task independent of the agent loop: sets cancel token, kills child process groups, aborts input injection, dismisses confirmation, stops audio, notifies UI.

---

## 9. Configuration Files

### 9.1 `config/models.yaml` (templates; model IDs are placeholders — verify current provider models at runtime/config time)

```yaml
# Logical model profiles. Users edit this file; OpenDive probes capabilities on first use.
# Tiers let the UI offer "Default" and "Fastest" profiles like Skydive.
default_profile: default

profiles:
  default:
    model: openai-chat-vision        # logical entry below
  fastest:
    model: openai-fast-vision

models:
  openai-chat-vision:
    adapter: openai
    provider_model: "${OPENAI_DEFAULT_MODEL}"   # set by user or discovered via /v1/models
    api_key_env: OPENAI_API_KEY
    transport: auto                  # auto | turn | realtime
    capabilities: [vision, tools, streaming]
    latency_tier: default
  openai-fast-vision:
    adapter: openai
    provider_model: "${OPENAI_FAST_MODEL}"
    api_key_env: OPENAI_API_KEY
    transport: auto
    capabilities: [vision, tools, streaming]
    latency_tier: fastest
  claude:
    adapter: anthropic
    provider_model: "${ANTHROPIC_MODEL}"
    api_key_env: ANTHROPIC_API_KEY
    transport: turn
    capabilities: [vision, tools, streaming]
    latency_tier: default
  gemini:
    adapter: google
    provider_model: "${GEMINI_MODEL}"
    api_key_env: GEMINI_API_KEY
    transport: auto                  # realtime/live if available and enabled
    capabilities: [vision, tools, streaming, realtime, native_audio]
    latency_tier: default
  local:
    adapter: ollama
    provider_model: "${OLLAMA_VISION_MODEL}"
    base_url: http://localhost:11434
    transport: turn
    capabilities: [vision, tools]
    latency_tier: local

fallback_chain: [openai-chat-vision, claude, gemini, local]
# Fallback is capability-aware: a text-only model is skipped for vision tasks;
# a model without native_audio falls back to STT transcripts.

pricing:  # USD per 1M tokens; user-editable, used for cost display/caps; verify before relying on it
  openai-chat-vision: {input: 0.0, output: 0.0, image: 0.0}
  # fill actual provider pricing in user config
```

Notes:
- No hardcoded claims about unreleased model names; user selects models via settings and `/models` discovery where available. Default profile chosen during onboarding (local model recommended for privacy/cost, cloud recommended for capability).
- Image token estimation per provider configurable.

### 9.2 `config/safety.yaml`

```yaml
blocked_patterns:
  - args: ["rm", "-rf", "/"]
  - args: ["format"]
  - args: ["shutdown", "/s"]
  - args: ["reg", "delete"]
  - args: ["Clear-RecycleBin"]
  - regex: "Remove-Item.*-Recurse.*-Force"

confirm_actions:
  shell: ["rm", "del", "rmdir", "Remove-Item", "shutdown", "format", "reg", "cmd /c", "powershell -enc", "python -c", "node -e", "bash -c"]
  browser: ["submit_form", "purchase"]
  file: ["delete", "move", "rename", "overwrite"]
  app: ["send_message", "send_email"]

rate_limit:
  actions_per_minute: 120
  max_shell_commands_per_minute: 30

confirmation:
  timeout_seconds: 3
  timeout_action: allow  # allow (Skydive-style pause-then-proceed) | deny (auto-cancel; default under strict)
```

### 9.3 User config `~/.opendive/config.yaml`

```yaml
capture:
  fps: 10
  ring_frames: 10
  max_image_dimension: 1280
  jpeg_quality: 80
  monitor: active          # active | all | <id>
  include_cursor: true
agent:
  max_steps: 50
  actions_per_plan: 1
  eager_execution: false
  history_actions: 20
  session_budget_usd: 2.00
  mouse_speed: normal      # slow | normal | fast
  safety_level: normal     # strict | normal | permissive
  confirmation:
    timeout_seconds: 3
    timeout_action: allow   # Skydive-style: proceed after countdown pause; strict level overrides to deny
voice:
  enabled: true
  mode: push_to_talk       # push_to_talk | continuous
  language: en
  audio_mode: auto         # auto | native | stt
  stt_provider: local      # local | whisper_api
model_profile: default     # default | fastest | custom
overlay:
  enabled: true
  exclude_from_capture: true
hotkeys:
  toggle_session: "Ctrl+Shift+Space"
  panic_stop: "Ctrl+Shift+Escape"
  toggle_overlay: "Ctrl+Shift+O"
  double_esc_stop: true
browser:
  mode: persistent_profile # persistent_profile | attach_existing_chrome
  profile_dir: "~/.opendive/browser-profile"
```

---

## 10. Cross-Platform Packaging & CI

### 10.1 Windows `.msi` / `.exe` (NSIS)

```bash
# Sidecar first (onedir) — must be run on Windows or with Windows Python env in CI
./scripts/build-sidecar.sh x86_64-pc-windows-msvc
# produces src-tauri/binaries/opendive-sidecar-x86_64-pc-windows-msvc.exe

cargo tauri build --target x86_64-pc-windows-msvc --bundles msi,nsis
# outputs: OpenDive_0.1.0_x64_en-US.msi, OpenDive_0.1.0_x64-setup.exe
```

- `tauri.conf.json` bundle: `targets: ["msi", "nsis"]`, `externalBin: ["binaries/opendive-sidecar"]`, WiX language en-US, NSIS `installMode: perMachine`. Tauri resolves the target-triple suffix automatically.
- Sign sidecar exe + final installers (EV cert). Start certificate enrollment in Phase 0 (lead time weeks).

### 10.2 Linux `.deb` / `.AppImage`

```bash
./scripts/build-sidecar.sh x86_64-unknown-linux-gnu
cargo tauri build --target x86_64-unknown-linux-gnu --bundles deb,appimage
```

- deb depends: `libx11-6`, `libxtst6`, `libwebkit2gtk-4.1-0`, `libasound2`, `xdg-utils` (xdotool no longer required; add `xdotool` optional if fallback used).
- X11 only for first release; Wayland portal support is Phase 5 experimental and documented in login screen/onboarding.

### 10.3 macOS `.dmg` / `.app`

- Build per arch because PyInstaller cannot cross-compile:
  - `macos-13` (x86_64) → sidecar `x86_64-apple-darwin`, build `x86_64-apple-darwin`.
  - `macos-14` (arm64) → sidecar `aarch64-apple-darwin`, build `aarch64-apple-darwin`.
- For universal app: `lipo`-merge the two sidecar binaries into an `universal-apple-darwin`-suffixed sidecar, or ship separate arch .dmg artifacts (recommended simpler: two signed/notarized DMGs per release, plus optional universal binary). If universal, name sidecar for the `universal-apple-darwin` target triple as Tauri expects.
- `entitlements.plist`: `com.apple.security.automation.apple-events`, `com.apple.security.device.audio-input`, `get-task-allow=false`. Screen Recording + Accessibility are user-granted via TCC (not entitlements) → onboarding flow with screenshots and deep links to System Settings panes.
- `Info.plist` keys: `NSAppleEventsUsageDescription`, `NSScreenCaptureUsageDescription`, `NSMicrophoneUsageDescription`, `NSAccessibilityUsageDescription`.
- Notarize each arch DMG with `xcrun notarytool submit --wait` + `stapler staple`. Start Apple Developer enrollment in Phase 0.

### 10.4 Fixed CI workflows

See §17.4 for full `ci.yml`. Release workflow outline (`.github/workflows/release.yml`):

```yaml
name: Release
on:
  push:
    tags: ["v*"]

permissions:
  contents: write

jobs:
  build:
    strategy:
      fail-fast: false
      matrix:
        include:
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            bundle: msi,nsis
          - os: ubuntu-22.04
            target: x86_64-unknown-linux-gnu
            bundle: deb,appimage
          - os: macos-13
            target: x86_64-apple-darwin
            bundle: dmg,app
          - os: macos-14
            target: aarch64-apple-darwin
            bundle: dmg,app
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: 20, cache: npm }
      - run: npm ci && npm run build
      - uses: actions/setup-python@v5
        with: { python-version: "3.11" }
      - uses: dtolnay/rust-toolchain@stable
        with: { targets: ${{ matrix.target }} }
      - uses: actions/setup-rust-cache # or Swatinem/rust-cache@v2
      - name: Linux system deps
        if: runner.os == 'Linux'
        run: |
          sudo apt-get update
          sudo apt-get install -y libwebkit2gtk-4.1-dev libx11-dev libxtst-dev libasound2-dev patchelf
      - name: Build sidecar
        run: bash scripts/build-sidecar.sh ${{ matrix.target }}
      - name: Install Tauri CLI
        run: cargo install tauri-cli --version "^2" --locked
      - name: Build Tauri bundle
        run: cargo tauri build --target ${{ matrix.target }} --bundles ${{ matrix.bundle }}
        env:
          TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
          APPLE_CERTIFICATE: ${{ secrets.APPLE_CERTIFICATE }}
          APPLE_CERTIFICATE_PASSWORD: ${{ secrets.APPLE_CERTIFICATE_PASSWORD }}
          APPLE_ID: ${{ secrets.APPLE_ID }}
          APPLE_PASSWORD: ${{ secrets.APPLE_PASSWORD }}
          APPLE_TEAM_ID: ${{ secrets.APPLE_TEAM_ID }}
          WINDOWS_CERT_PFX: ${{ secrets.WINDOWS_CERT_PFX }}
          WINDOWS_CERT_PASSWORD: ${{ secrets.WINDOWS_CERT_PASSWORD }}
      - uses: actions/upload-artifact@v4
        with:
          name: bundle-${{ matrix.target }}
          path: src-tauri/target/${{ matrix.target }}/release/bundle/

  release:
    needs: build
    runs-on: ubuntu-latest
    steps:
      - uses: actions/download-artifact@v4
        with:
          pattern: bundle-*
          path: artifacts
          merge-multiple: true
      - uses: softprops/action-gh-release@v2
        with:
          files: artifacts/**/*
          generate_release_notes: true
```

- Set secrets in repo settings; fork PRs don't receive secrets (CI only tests, release signs on tags from main).
- Signing/notarization verification steps enabled once certificates exist.

---

## 11. Documentation Plan (`docs/`)

| File | Content | Audience |
|---|---|---|
| `README.md` | Pitch, demo GIF, **downloads + install/setup for users and devs**, 3-step quickstart, screenshots, docs map, "how to contribute" link, license. Storefront — must be excellent | All |
| `docs/codebase-map.md` | **Which file does what**: annotated repo tree, entry points (`src-tauri/src/main.rs`, `sidecar/main.py`, `src/main.tsx`), per-module responsibility table, request/data flow from UI → Rust → sidecar/model, "where to change X" index (add tool, add adapter, change policy, add sidecar method, change overlay), config file reference | New contributors / AI agents |
| `docs/architecture.md` | System diagram, transport split (realtime vs turn), data flow, coordinate mapping, cancellation model, invariants | Developers |
| `docs/api/sidecar.md` | JSON-RPC protocol: methods, params, responses, timeouts, heartbeat, cancellation | Sidecar contributors |
| `docs/api/tauri-commands.md` | Frontend ↔ Rust IPC commands + events/channels | Frontend devs |
| `docs/api/tools.md` | Normalized tool schema: every tool, params, examples, safety classification | Model adapter / tool devs |
| `docs/guides/user-guide.md` | Install (Windows/macOS/Linux), first-run permissions onboarding, voice/text, safety levels, confirmations, audit log, uninstall | End users |
| `docs/guides/developer-guide.md` | Prereqs, clone, install deps, run dev (`npm ci`, `cargo tauri dev`, sidecar run), run tests, build sidecar, build Tauri, packaging, troubleshooting dev env | Contributors |
| `docs/guides/plugin-guide.md` | Add a new tool / model adapter / sidecar method (with "files to touch" checklists matching codebase-map) | Plugin authors |
| `docs/guides/safety-guide.md` | Policy engine, rule customization, limitations (heuristic, not sandbox) | Advanced users / enterprise |
| `docs/models.md` | Selecting models/profiles, API keys, local models, realtime vs turn, costs | Users |
| `docs/troubleshooting.md` | Permissions, Wayland caveats, sidecar crashes, coordinate issues | All |
| `CONTRIBUTING.md` | How to join: fork/clone, dev setup, code style, Conventional Commits, tests, PR process, claiming issues, labels, communication channels | Contributors |
| `SECURITY.md` | Threat model, disclosure | Security researchers |
| `CHANGELOG.md` | Version history (Keep a Changelog) | All |

Local-only counterparts (never uploaded): `.brain/CODEBASE_MAP.md`, `.brain/AGENTS.md`, `.skills/*/SKILL.md` (§7.2–7.3). Public docs must stand on their own without them.

README required sections (order): 1) name + one-line pitch + demo GIF, 2) Install & Setup (prebuilt downloads per OS + permissions), 3) Quickstart (first task), 4) Features / Skydive parity summary, 5) Safety & Privacy summary, 6) Build from source (link to developer-guide), 7) Docs map (link codebase-map), 8) Contributing (link CONTRIBUTING + good first issues), 9) License.

Each guide includes runnable snippets and links to codebase-map entries; README includes a real demo GIF once Phase 1 works.

---

## 12. Testing Strategy

| Layer | Tool | Scope |
|---|---|---|
| Rust unit | `cargo test` | Safety policy (incl. obfuscated-command cases), confirmation state machine, config, coordinate mapper (per-OS fixtures), history budgeting, cost cap, image downscale/encode |
| Rust integration | `cargo test --test` | Agent loop with fake `ScreenSource`, fake `InputSink`, fake LLM adapter (scripted tool calls): confirmations, cancel, takeover, parallel restrictions, re-observation, fallback router |
| Python sidecar | `pytest` + `ruff` | RPC dispatcher, cancellation, timeouts, browser helpers with mocks, UIA adapters with stubbed backends |
| Frontend | Vitest + Testing Library | Stores, confirm dialog countdown (proceed on timeout in normal, deny under strict, immediate Deny), overlay rendering logic, settings |
| E2E (opt-in/self-hosted) | Custom harness + Playwright for web UI | Real desktop flows on Windows/macOS/Linux runners with interactive sessions and granted TCC permissions. GitHub-hosted runners can't grant macOS Screen Recording/Accessibility or provide an interactive desktop reliably → keep required CI on fakes; label real E2E as optional/nightly on dedicated runners |
| Performance | criterion + harness | Frame encode time, capture→request overhead, injector latency, kill-switch latency |
| Compatibility | CI build matrix | Smoke test: app launches, sidecar ping, config load, exit clean |

Critical E2E scenarios (opt-in runners):

1. Type task → agent opens app/browser → navigates → done.
2. Mock audio → transcript → click button (and native-audio path when adapter available).
3. Safety: `rm -rf /` request → blocked + audit logged.
4. Safety: destructive file op → confirmation with countdown; no response in `normal` → proceeds after pause (Skydive-style); no response in `strict` → denied; Deny clicked → cancelled immediately; audited.
5. Interrupt mid-action (mouse takeover / Esc×2 / hotkey) → loop exits, shell child killed, clean state.
6. Overlay annotation appears/disappears and is excluded from capture.
7. Mixed-DPI click accuracy test.
8. Sidecar crash → supervisor restart → pending calls fail gracefully.
9. 100+ action cycles soak without crash/leak.

---

## 13. Roadmap & Phases (revised timeline)

Assumes a small team (2–3 engineers); a solo maintainer should plan for roughly 1.5–2× the durations. Phases overlap where marked.

### Phase 0 — Foundation & OSS Setup (Weeks 1–2)
- [ ] Repo scaffold: Tauri 2 + React + TS + Python sidecar skeleton (§7 structure)
- [ ] Create local-only `.brain/` brain files + `.skills/` skill files, add `.brain/`/`.skills/` to `.gitignore` and verify they are untracked (§7.1–7.3)
- [ ] Write README (pitch, install/setup, quickstart, docs map, Contributing link) + public `docs/codebase-map.md` + CONTRIBUTING (how to join, setup, style, PRs) (§11)
- [ ] Community files, templates, labels, branch protection, Discussions (§17) — before any code push
- [ ] Sidecar JSON-RPC async dispatcher working end-to-end (echo/ping/heartbeat)
- [ ] Config loading (`models.yaml`, `safety.yaml`, user config)
- [ ] CI (`ci.yml`) green on 3 OSes (lint/test/build)
- [ ] Start Apple Developer + Windows EV cert enrollment (lead time!) and Tauri signing keys
- [ ] Trait skeletons: `ScreenSource`, `InputSink`, `TurnSession`, `Mock` implementations for tests
- **Deliverable:** empty app launches on 3 OSes, pings sidecar, talks to a fake model adapter, exits cleanly; CI green on PRs.

### Phase 1 — MVP Core: Turn-based Agent Loop (Weeks 3–6)
- [ ] Capture engine: xcap + encoded ring buffer + `CoordinateMapper`
- [ ] Input injector: enigo click/type/key/scroll + cancellation checks
- [ ] Shell tool: process groups, timeout, kill, output encoding
- [ ] Safety gate: policy + audit log (local metadata, 0600) + kill switch core (stop button/hotkey)
- [ ] OpenAI adapter (`TurnSession`, streaming tool calls) + image pipeline
- [ ] Agent loop: observe → plan → act → observe with re-observation default, tool schema, history budgeting
- [ ] Chat UI: text task input, session history, stop button, status; basic settings
- [ ] Windows `.msi`/NSIS build working; Linux/macOS dev builds
- **Deliverable:** "type a task → agent runs shell + clicks screen → completes" on Windows (and dev runs on macOS/Linux X11).

### Phase 2 — GUI Control, Safety UX, Multi-Provider (Weeks 7–11)
- [ ] Sidecar concurrency + supervisor/heartbeat/restart
- [ ] UIA: `uiautomation` (Win), PyObjC AX (mac), `pyatspi` (Linux); `click_element`, `uia.*` tools
- [ ] Playwright browser tool with persistent profile (optional existing-Chrome CDP attach)
- [ ] OCR fallback tool
- [ ] Confirmation UI: modal, countdown, Allow/Deny/Allow-session, Skydive-style proceed on timeout (strict → deny)
- [ ] Full tool schema implemented (drag, file ops, clipboard, launch_app, wait_until, ask_user, done)
- [ ] Anthropic + Gemini adapters (TurnSession); capability-aware fallback router; cost tracking/budget cap
- [ ] Linux `.deb`/`.AppImage` + macOS `.dmg` builds pass smoke tests
- **Deliverable:** agent drives native apps via accessibility tree + browser via Playwright on all 3 OSes (Linux X11); confirmations and fallbacks work.

### Phase 3 — Voice, Overlay, Realtime Transport (Weeks 12–16)
- [ ] Audio capture (cpal) + VAD/end-of-speech
- [ ] STT path: local whisper-rs + cloud Whisper; partial transcripts
- [ ] Realtime transport: WebSocket session support for providers with live APIs + native audio streaming; capability auto-selection
- [ ] Draft planning from partial transcript; eager-execution option
- [ ] Overlay windows: transparent, click-through, per-monitor, capture-excluded; highlight/circle/arrow/text/path rendering; text style customization
- [ ] Mouse-speed animation (slow/normal/fast) with cancellable interpolation
- [ ] Global hotkeys (Tauri plugin), tray icon/menu, onboarding permissions flow
- [ ] Takeover detection (raw-input taps per OS) + Esc×2 active-session stop + panic kill switch completion
- **Deliverable:** voice-first session with live overlay; user interruption/takeover works; tray controls; realtime tier where supported.

### Phase 4 — Polish, Safety Hardening, Signing (Weeks 17–20)
- [ ] Safety levels in settings UI; strict/normal/permissive behavior complete; shell normalization/obfuscation detection tests
- [ ] Rate limiting + kill-switch stress tests
- [ ] In-app audit log viewer + safety-trigger record (redacted transcript, screen summary)
- [ ] Teaching mode: annotate UI on request (circles/arrows + explanation)
- [ ] Settings panel: models/profiles/tiers, API keys (secure store), hotkeys, capture fps, mouse speed, budget
- [ ] Multi-monitor overlay/coordinate handling; DPI test matrix; cursor compositing
- [ ] Sidecar `onedir` packaging + per-arch builds; performance pass (local overhead targets, startup, memory)
- [ ] Windows EV code signing; Apple Developer ID signing + notarization for both arches
- [ ] Release workflow end-to-end dry run
- **Deliverable:** signed, notarized builds for all platforms with polished UI/safety.

### Phase 5 — Extensibility, Launch, v1.0 (Weeks 21–24)
- [ ] Local model adapter (Ollama/vLLM) with vision models, documented limitations
- [ ] Plugin system: manifest-based custom tools/adapters in `~/.opendive/plugins/` (opt-in loading, validation, docs)
- [ ] Wayland support via xdg-desktop-portal (capture + RemoteDesktop input) — marked experimental
- [ ] Homebrew tap + Chocolatey + Snap packages
- [ ] Full docs populated; troubleshooting; models/safety guides
- [ ] Demo video/GIFs, README polish, launch posts
- [ ] External security review/threat model pass; address findings
- [ ] `v1.0.0` release + CHANGELOG
- **Deliverable:** public v1.0 launch with downloads for Windows/macOS/Linux (X11; Wayland experimental).

Post-1.0 backlog: multi-monitor action workflows, multi-agent delegation, wake-word, encrypted settings sync, mobile companion approval, remote sessions, plugin marketplace, fine-tuned local grounding model, Rust-native UIA (reduce sidecar).

---

## 14. Risks & Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Vision models bad at screen grounding | Low success | Prefer accessibility-tree tools; OCR fallback; coordinate mapper accuracy tests; frontier model default in onboarding |
| "Continuous video" parity limited to realtime-capable providers | Feature gap vs Skydive | Dual transport; clear UI indication of active transport; periodic frame sampling on turn-based |
| Frame/audio token cost runaway | Cost surprise | Token/cost display, per-session budget cap, downscaled JPEG frames, configurable fps, default local profile option |
| Skydive-style countdown auto-proceeds if user is AFK | Destructive action runs unattended | Prominent modal + audible alert, one-click Deny, `strict` defaults to deny-on-timeout, audit record; users can require always-confirm per action class |
| Regex policy bypass / prompt injection from screen | Harmful action | Layered defense: confirmations, inline-code confirmation, rate limits, audit, per-session scoping; documented as not a sandbox; external audit |
| Coordinate mismatch on mixed DPI/multi-monitor | Wrong clicks | Dedicated `CoordinateMapper` + per-OS tests; synthetic click verification (check cursor/a11y hit) where feasible |
| macOS accessibility/screen-recording permission friction | Users can't start | In-app onboarding with screenshots/deep links; permission status checks; clear errors |
| macOS notarization/signing delays | Release blocked | Start enrollment Phase 0; automate sign/notarize in CI; beta channel test |
| Windows EV cert lead time / AV false positives | Install friction | Start Phase 0; onedir sidecar; submit to Microsoft; sign all binaries |
| Playwright browser fresh profile mismatch | Agent can't use logged-in sites | Persistent profile default; documented opt-in attach-to-existing-Chrome via CDP; onboarding explanation |
| Existing Chrome CDP port exposure | Local attack surface | Loopback-only, random port, explicit opt-in warning, closed when session ends |
| Sidecar crash / Playwright blocking | Bad UX | Async dispatcher, timeouts, supervisor auto-restart, per-method serialization; degrade gracefully |
| Wayland input capture/injection limits | Linux users blocked | X11-first; detect session type; onboarding warning; portal Phase 5 experimental |
| Takeover false positives (agent's own cursor motion) | Session cancels itself | Synthetic event tagging + timing windows; threshold tuning; tests |
| Esc×2 conflicts with apps | Annoying/unexpected stops | Active only during sessions; alternative panic hotkey; documented |
| Shell child processes outlive cancel | Runaway action | Process groups/Job Objects killed on cancel; timeouts; kill-switch tests |
| Large installer if Chromium bundled | 150 MB+ | Download browser on first use with consent; size target <120 MB |
| PyInstaller onefile startup/AV | Slow start/false positives | Use `--onedir`; per-arch builds |
| Real API changes break adapters | Breakage | Capability probing; contract tests with recorded fixtures; capability-aware fallback chain |
| Model API images stale between plan steps | Wrong clicks | Re-observe between actions by default; batch restrictions |
| API cost runaway | Users spend too much | Budget cap + warnings; local default option |
| Trademark/legal | Takedown risk | Name OpenDive, original assets, no OpenAI branding; clean-room from public docs |
| Screen capture leaks sensitive data | Privacy harm | Ephemeral buffers; overlay excluded; no disk writes; warn on password prompts; audit redaction |
| Timeline slips with 3-OS scope | Delayed launch | Phases ship usable milestones; Windows-first validation; solo-maintainer expectations adjusted |

---

## 15. Success Metrics (revised, realistic boundaries)

| Metric | Target | Notes |
|---|---|---|
| Task success on OSWorld-style bench | Comparable accuracy to baseline model's CUA use | Dependent on chosen model |
| Local overhead: frame available → model request sent | < 100 ms (default), < 50 ms (fastest path) | Local measurement only |
| End-to-end action speed improvement vs. screenshot loop | Measured and reported per model/transport; target ≥ 3–5× on supported realtime APIs (Skydive reports 17×/26× with its proprietary stack) | Don't promise vendor-specific multiples; report honestly |
| Cold startup | < 3 s with sidecar; main window < 2 s | Reference hardware |
| Memory | idle < 200 MB; active 1080p streaming < 450 MB | Measured |
| Binary/installer size | < 120 MB excluding optional browser | Measured |
| Kill-switch latency during action | < 500 ms | Tested |
| Crash-free sessions | > 99% | Telemetry opt-in only / local metrics |
| User-reported safety incidents | 0 | Tracked |
| Downloads/stars/contributors | Aspirational community goals (e.g., 10k downloads / 2k stars / 20 contributors in 6 months) | Not engineering gates |

---

## 16. Immediate Next Steps

1. Initialize repo and push plan + OSS files (§17) — governance before code. **Do not commit `.brain/` or `.skills/`** (add to `.gitignore` first and check `git status`).
2. Create local-only `.brain/` files (§7.2) and `.skills/` skill files (§7.3) for your AI/dev workflow; verify they are gitignored. Produce public `docs/codebase-map.md` (which file does what) as the code lands.
3. Write `README.md` with pitch, install/setup, quickstart, placeholder demo GIF, docs map, "Contributing" link; add repo topics (`computer-use`, `agent`, `tauri`, `llm`, `automation`, `open-source`). Write `CONTRIBUTING.md` join/setup flow.
4. Implement Phase 0 scaffold: Tauri + React + async sidecar echo + config loading + CI.
5. Create 5–10 well-scoped `good first issue` items (e.g., "Implement `coords.rs` unit tests for mixed-DPI fixtures", "Add Anthropic adapter fixture tests", "Add Windows smoke workflow", "Write onboarding permission docs").
6. Start certificate enrollments and set up signing secrets placeholders.
7. Build Phase 1 loop with fake adapters first, then wire OpenAI streaming.
8. Prove the loop on Windows within Phase 1; keep milestone demos in Discussions/CHANGELOG.

---

## 17. Open-Source Workflow & Community Plan

This section is the operational contract for how OpenDive goes from "first push" to "strangers contribute and improve it".

### 17.1 Repository bootstrap

```bash
git init
git add .
git commit -m "chore: initial OpenDive scaffold"
git branch -M main
git remote add origin https://github.com/<org>/opendive.git
git push -u origin main
```

Before the first public push, ensure: LICENSE, README (with install/setup + docs links), CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CHANGELOG, `docs/codebase-map.md`, .gitignore (no `target/`, `node_modules/`, `*.exe`, `.env`, keys, **and no `.brain/`, `.skills/`, `.opencode/`, `.claude/`**), ISSUE_TEMPLATE, PR template, CI workflow.

**Never upload:** `.brain/` (brain files), `.skills/` (skill files), local tool config, secrets, build artifacts. Before every push run:

```bash
git status --short          # confirm .brain/ and .skills/ do not appear
git check-ignore -v .brain/AGENTS.md .skills/opendive-dev/SKILL.md   # must report ignored
```

Complete GitHub's "Community Standards" checklist to green. Public repo must be self-sufficient: code + README (what/install/setup) + CONTRIBUTING (how to join) + docs (which file does what, how each part works).

### 17.2 Required community files

| File | Contents |
|---|---|
| `LICENSE` | Apache-2.0 full text |
| `README.md` | What/why, demo GIF, **Install & Setup (users + devs)**, Quickstart, Feature parity highlights, Docs map (`docs/codebase-map.md`, guides), Safety/privacy summary, Contributing link, License |
| `docs/codebase-map.md` | Which file does what: annotated tree, entry points, module table, "where to change X" index, config reference |
| `CONTRIBUTING.md` | Dev setup (`npm ci`, `cargo tauri dev`, sidecar setup), code style (Rust: `cargo fmt`, `cargo clippy -- -D warnings`; Python: `ruff`; TS: Prettier + ESLint), Conventional Commits (`feat:`, `fix:`, `docs:`), how to run tests, PR expectations (small, one feature/PR, link issue), claiming issues ("comment 'I'll take this'"), where to ask questions |
| `CODE_OF_CONDUCT.md` | Contributor Covenant 2.1 + contact email |
| `SECURITY.md` | Supported versions, private disclosure email / GitHub Security Advisory, threat model summary, 90-day disclosure policy |
| `CHANGELOG.md` | Keep a Changelog format; thank contributors in release notes |
| `MAINTAINERS.md` | Owners, areas (capture, safety, sidecar, UI), triage responsibilities |

### 17.3 Issue & PR templates (contents already drafted — create in `.github/`)

`ISSUE_TEMPLATE/bug_report.yml`:

```yaml
name: Bug report
description: Something broke
labels: [bug, needs triage]
body:
  - type: textarea
    attributes: { label: "What happened?", description: "Also paste any error from logs" }
    validations: { required: true }
  - type: textarea
    attributes: { label: "Steps to reproduce" }
    validations: { required: true }
  - type: input
    attributes: { label: "OS + version", placeholder: "Windows 11 24H2 / macOS 15.2 / Ubuntu 24.04 X11" }
    validations: { required: true }
  - type: input
    attributes: { label: "OpenDive version", placeholder: "v0.1.0 or commit SHA" }
  - type: dropdown
    attributes: { label: "Safety level", options: [strict, normal, permissive] }
  - type: textarea
    attributes: { label: "Logs / screenshots", description: "Redact API keys and personal screen content" }
```

`ISSUE_TEMPLATE/feature_request.yml`:

```yaml
name: Feature request
description: Suggest an improvement
labels: [enhancement]
body:
  - type: textarea
    attributes: { label: "Problem / use case" }
    validations: { required: true }
  - type: textarea
    attributes: { label: "Proposed solution" }
  - type: textarea
    attributes: { label: "Alternatives considered" }
  - type: checkboxes
    attributes:
      label: Scope
      options:
        - label: I can help implement this
        - label: Related to safety/security (tag maintainers for review)
```

`ISSUE_TEMPLATE/config.yml`:

```yaml
blank_issues_enabled: false
contact_links:
  - name: Questions & ideas
    url: https://github.com/<org>/opendive/discussions
    about: Ask questions, share setups, show and tell
  - name: Security vulnerability
    url: https://github.com/<org>/opendive/security/advisories/new
    about: Report privately — do not open a public issue
```

`.github/pull_request_template.md`:

```markdown
## What does this PR do?
## Related issue (closes #123)
## How was it tested?
- [ ] `cargo fmt --check` / `cargo clippy -- -D warnings` / `cargo test` pass
- [ ] `ruff check sidecar/` / `pytest` pass
- [ ] `npm run lint` / `npm test` pass
- [ ] Tested manually on: Windows / macOS / Linux (X11)
## Safety impact
- [ ] No safety-relevant behavior changed
- [ ] Safety-relevant: policy tests added and reviewed
## Checklist
- [ ] Updated docs
- [ ] Added/updated tests
- [ ] Conventional Commit title (`feat:`, `fix:`, `docs:`, `chore:`)
```

### 17.4 CI (`.github/workflows/ci.yml`) — tailored

Runs on every push/PR; required by branch protection.

```yaml
name: CI
on:
  push:
    branches: [main]
  pull_request:

jobs:
  rust:
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, windows-latest, macos-14]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
        with: { workspaces: "src-tauri -> target" }
      - name: Linux system deps
        if: runner.os == 'Linux'
        run: sudo apt-get update && sudo apt-get install -y libwebkit2gtk-4.1-dev libx11-dev libxtst-dev libasound2-dev patchelf
      - working-directory: src-tauri
        run: cargo fmt --check
      - working-directory: src-tauri
        run: cargo clippy --all-targets -- -D warnings
      - working-directory: src-tauri
        run: cargo test

  python:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with: { python-version: "3.11" }
      - run: pip install -r sidecar/requirements.txt ruff pytest
      - run: ruff check sidecar/
      - run: pytest sidecar/ -q

  frontend:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: 20, cache: npm }
      - run: npm ci
      - run: npm run lint
      - run: npm run test -- --run
      - run: npm run build
```

Notes:
- CI uses fake adapters/fakes for GUI-dependent tests; real desktop E2E is optional/nightly on dedicated runners.
- Windows/macOS Rust jobs validate cross-platform compilation of core crates; sidecar tests are platform-marked and run in a matrix job when sidecar platform code grows.

### 17.5 Labels, branch protection, Discussions

Create labels:

| Label | Meaning |
|---|---|
| `good first issue` | Small, self-contained, documented — newcomer friendly (keep 5–10 open at all times) |
| `help wanted` | Maintainers want community help |
| `bug`, `enhancement`, `docs`, `security` | Type |
| `needs triage`, `needs review`, `blocked`, `wip` | Status |
| `area: core`, `area: capture`, `area: safety`, `area: sidecar`, `area: ui`, `area: docs` | Component |
| `platform: windows`, `platform: macos`, `platform: linux` | Platform |

Repository settings:
- Protect `main`: require PR before merging, require CI checks, require ≥1 review, dismiss stale reviews on new commits, require conversation resolution, no direct pushes (applies to maintainers too).
- Enable Discussions (categories: General, Ideas, Show and tell, Q&A, Polls).
- Set topics: `computer-use`, `agent`, `tauri`, `llm`, `desktop-automation`, `ai-agent`.
- Enable private vulnerability reporting (GitHub Security Advisories).

### 17.6 Contribution flow & roles

Standard fork model: fork → clone → add upstream → feature branch → commit (Conventional Commits) → push fork → open PR → CI runs → review → squash-merge → credit in git log & CHANGELOG.

Keep forks synced:

```bash
git fetch upstream
git checkout main
git merge upstream/main   # or rebase
git push origin main
```

| Role | Capabilities |
|---|---|
| Maintainer/owner | Merge PRs, release, settings, security advisories |
| Collaborator | Push branches, review PRs, triage |
| Triager | Label/close issues |
| Contributor | Fork, PR, comment, Discussions |

Promote contributors to collaborator/maintainer after several quality PRs; record in `MAINTAINERS.md`. Response SLA: first response to PR/issue within ~48h (fast response is the #1 retention factor).

### 17.7 Release flow

```bash
# SemVer: 0.x.y while unstable, 1.0.0 at stable
git tag -a v0.1.0 -m "First release"
git push origin v0.1.0
```

Tag triggers `release.yml` → builds sidecars + Tauri bundles on all targets → creates GitHub Release with artifacts and generated notes. Signing secrets only available on tag builds from main. Release notes credit contributors and link closed issues.

### 17.8 Community health practices (how to attract & keep contributors)

- Keep 5–10 `good first issue` items open; scope them precisely (file, acceptance criteria, docs pointer). Bad: "Add OpenAI adapter". Good: "Implement `llm/openai.rs` TurnSession streaming per `docs/api/tools.md`; add fixture tests."
- Make onboarding verifiable on a fresh machine: `npm ci && npm run build && cargo tauri dev` and `pytest sidecar/` must work from `CONTRIBUTING.md` alone; test it yourself periodically.
- README demo GIF is mandatory once Phase 1 runs — people contribute to what they can see.
- Review kindly and specifically; thank contributors in PRs, CHANGELOG, and release notes.
- Weekly-ish triage: label new issues, close duplicates politely, convert vague issues into scoped tasks, mark `help wanted`.
- Publish a short roadmap/discussions post after each phase; invite input before big design decisions, especially safety/privacy.
- Security reports go only through private advisories; never ask for public disclosure of vulnerabilities.

### 17.9 Pre-launch checklist

- [ ] LICENSE, README (install/setup + quickstart + docs map + Contributing link), CONTRIBUTING (how to join), CODE_OF_CONDUCT, SECURITY, CHANGELOG, .gitignore
- [ ] `docs/codebase-map.md` (which file does what), `docs/guides/developer-guide.md` (setup/build/test), `docs/guides/user-guide.md` (install/permissions)
- [ ] `.brain/` and `.skills/` exist locally and are gitignored; `git check-ignore` confirms they are not uploaded (and none of their contents appear in git history)
- [ ] `.github/ISSUE_TEMPLATE/{bug_report,feature_request,config}.yml` and `pull_request_template.md`
- [ ] `.github/workflows/ci.yml` passing on main and on a test PR from a fork
- [ ] Labels created; 5–10 `good first issue` issues open; Discussions enabled
- [ ] Branch protection on main (PR + CI + 1 review)
- [ ] Repo topics set
- [ ] MAINTAINERS.md with owners and response expectations
- [ ] Release dry-run (tag pre-release) produces artifacts on all targets

---

## Appendix A — Key References (single source of truth per purpose)

| Purpose | Crate / Package |
|---|---|
| Cross-platform capture | Rust `xcap` (Py: `mss` for tests/tools only) |
| Cross-platform input | Rust `enigo` |
| Global hotkeys | Tauri `global-shortcut` plugin; OS raw-input APIs for takeover/Esc×2 (no `rdev`) |
| Audio | Rust `cpal` |
| Browser | Python `playwright` in sidecar only (remove `chromiumoxide` from scope) |
| Windows UIA | Python `uiautomation` (Rust `windows` crate post-1.0) |
| macOS AX | Python PyObjC ApplicationServices |
| Linux AT-SPI | Python `pyatspi` |
| OCR | `rapidocr` (fallback `pytesseract`) |
| STT | Rust `whisper-rs` / cloud Whisper API |
| Tauri sidecar | https://v2.tauri.app/develop/sidecar/ |
| Tauri bundle config | https://v2.tauri.app/reference/config/#bundleconfig |
| Skydive public description | https://openai.com/index/meet-skydive/ |

---

## Appendix B — Concrete Tool Flow (revised, honest timing)

Task: "open chrome, go to example.com, scroll down"

```
Turn 1 (TurnSession):
  Capture: latest encoded frame (desktop, downscaled JPEG)
  Plan stream:
    → tool call: launch_app(app="chrome", args=["--remote-debugging-port=<loopback>"]) or shell
    → (optional) wait(ms=2000) if emitted as separate step
  Safety: launch_app chrome → allow
  Execute: launch app
  Observe: capture fresh frame; focus change event

Turn 2:
  Plan stream:
    → tool call: browser(action="goto", url="https://example.com")
  Safety: browser goto → allow
  Sidecar: Playwright goto(...) → ok
  Overlay: subtle highlight on URL bar

Turn 3:
  Capture: fresh frame (page loaded)
  Plan stream:
    → tool call: scroll(dy=800)
  Safety: allow
  Execute: scroll wheel at viewport
  Re-observe frame

Turn 4:
  Plan stream:
    → tool call: done(summary="Opened Chrome, navigated to example.com, scrolled down.")
  Loop exits → DONE
```

Timing note: local overhead per turn is tens of milliseconds (capture→request, tool dispatch); total wall time is dominated by model inference and site load. With a realtime transport the model receives frames while the scroll animation runs and can issue the next step without a full round-trip gap; don't publish a fixed "3 seconds" total that depends on external models.

---

This document is the complete specification and delivery/community plan for OpenDive v0.2. Start with Phase 0, push governance files first (§17), then build the turn-based loop against fake adapters before wiring a real provider.
