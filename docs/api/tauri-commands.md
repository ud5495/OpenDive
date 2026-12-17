# Tauri IPC Commands (Frontend ↔ Rust)

The frontend calls commands via `invoke` from `@tauri-apps/api/core` and listens to events via `listen` from `@tauri-apps/api/event`. All commands are registered in `src-tauri/src/commands.rs` and `lib.rs`.

## Commands

| Command | Args | Returns | Notes |
|---|---|---|---|
| `get_status` | — | `{ state: string, sidecar: string, session_id?: string }` | Current agent state (`idle`, `listening`, `planning`, `acting`, `confirming`, `interrupted`, `done`) |
| `start_task` | `{ task: string }` | `{ session_id: string }` | Starts a session (Phase 0: stores task + emits state; real loop in Phase 1) |
| `stop_task` | — | `{ ok: true }` | Triggers cancel token (same path as panic stop) |
| `ping_sidecar` | — | `{ pong: boolean, version?: string, error?: string }` | Calls `sys.ping` over JSON-RPC |
| `get_settings` | — | `Settings` | Merged defaults + `~/.opendive/config.yaml` |
| `save_settings` | `{ settings: Settings }` | `{ ok: true }` | Persists to `~/.opendive/config.yaml` |
| `get_models` | — | `ModelsConfig` | Parsed `config/models.yaml` |
| `get_history` | — | `ActionRecord[]` | In-memory session history |
| `respond_confirmation` | `{ actionId: string, choice: "allow" \| "deny" \| "allow_session" }` | `{ ok: boolean }` | Resolves a pending confirmation (timeout handled in Rust). Tauri maps the JS `actionId` argument to the Rust `action_id` parameter |
| `get_audit_tail` | `{ lines?: number }` | `{ entries: string[] }` | Last N lines of `~/.opendive/audit.log` (redacted) |

### Types

`Settings` mirrors the user config in `plan.md` §9.3:

```ts
interface Settings {
  capture: { fps: number; ring_frames: number; max_image_dimension: number; jpeg_quality: number; monitor: "active" | "all" | number; include_cursor: boolean };
  agent: { max_steps: number; actions_per_plan: number; eager_execution: boolean; history_actions: number; session_budget_usd: number; mouse_speed: "slow" | "normal" | "fast"; safety_level: "strict" | "normal" | "permissive"; confirmation: { timeout_seconds: number; timeout_action: "allow" | "deny" } };
  voice: { enabled: boolean; mode: "push_to_talk" | "continuous"; language: string; audio_mode: "auto" | "native" | "stt"; stt_provider: "local" | "whisper_api" };
  model_profile: string;
  overlay: { enabled: boolean; exclude_from_capture: boolean };
  hotkeys: { toggle_session: string; panic_stop: string; toggle_overlay: string; double_esc_stop: boolean };
  browser: { mode: "persistent_profile" | "attach_existing_chrome"; profile_dir: string };
}
```

## Events (Rust → Frontend)

| Event | Payload | When |
|---|---|---|
| `session-state` | `{ state: string, session_id?: string }` | State transitions |
| `action` | `ActionRecord` | After each executed/blocked/denied action |
| `confirm-request` | `{ actionId, summary, actionClass, timeoutSeconds, timeoutAction, deadlineMs }` | Policy returns `Confirm`; frontend shows modal + countdown (camelCase payload, matching `ConfirmRequest` in `src/types.ts`) |
| `overlay-draw` | `{ ops: DrawOp[] }` | Overlay annotations (rect, circle, arrow, text, path, clear) |
| `overlay-mode` | `{ visible: boolean }` | Toggle overlay |
| `sidecar-status` | `{ state: "starting" \| "ready" \| "restarting" \| "failed", message?: string }` | Supervisor changes |
| `agent-message` | `{ role: "assistant" \| "user", text: string }` | Chat transcript updates |

## Confirmation timeout contract

The Rust side owns the deadline and final decision; the frontend only displays the countdown and sends user choices. If the user sends nothing before the deadline:

- `timeout_action == "allow"` (Skydive-style default in `normal`/`permissive`): action proceeds and is audited as `timeout=allow`.
- `timeout_action == "deny"` (or `safety_level == "strict"`): action is denied and audited as `timeout=deny`.

Clicking **Deny** always cancels immediately.

See `src-tauri/src/safety/confirm.rs` and `src/components/ConfirmDialog.tsx`.
