# Safety Guide

OpenDive can observe your screen, hear your voice, inject mouse/keyboard input, and run commands. Safety is layered. **The policy engine is heuristic defense-in-depth, not a sandbox.** Read this before customizing rules or using `permissive`.

## Layers

1. **Policy gate** (`src-tauri/src/safety/policy.rs`): every action is classified before execution as `Block`, `Confirm`, or `Allow` using `config/safety.yaml` and the active safety level.
2. **Confirmations** (`safety/confirm.rs` + `ConfirmDialog.tsx`): destructive categories require user review.
3. **Rate limits** (`safety/rate_limit.rs`): caps actions/min and shell commands/min.
4. **Audit log** (`safety/audit.rs`): local record of every action and all safety triggers, redacted.
5. **Kill switch** (`hotkeys.rs` + cancel token): stop button, panic hotkey, `Esc Esc` while active, mouse takeover.
6. **OS boundaries:** secure desktops (Windows UAC, macOS secure input) cannot be driven by synthetic input; failures surface as tool errors.

## Safety levels

| Level | Confirms | Blocks | Confirmation timeout |
|---|---|---|---|
| `strict` | Every shell, browser submit, file op, type, launch_app | rm/del/format/shutdown/recycle patterns | **Deny** (cancel) |
| `normal` (default) | Destructive ops, inline interpreter code, sends/emails, purchases, submits, file delete/move/rename/overwrite | High-risk patterns (see below) | **Allow** (Skydive-style pause then proceed) |
| `permissive` | Hard-blocked patterns still block; minimal confirms | Hard-blocked patterns; rate limits | Allow |

### Confirmation countdown semantics

- Dialog shows: action summary, class, countdown timer, buttons **Allow**, **Deny**, **Allow always this session** (scoped to the exact normalized action pattern).
- `confirmation.timeout_seconds` defaults to `3`; `0` waits indefinitely.
- `confirmation.timeout_action`:
  - `allow` — if the countdown ends with no response, the action proceeds. This matches Skydive's "pause for a few seconds" behavior and is the default in `normal`/`permissive`.
  - `deny` — timeout cancels the action; this is forced under `strict`.
- Clicking **Deny** always cancels immediately.
- Every confirmation outcome (`allow`, `deny`, `timeout=allow`, `timeout=deny`, `allow_session`) is written to the audit log.
- If you walk away from the machine, use `strict` or set `timeout_action: deny` so unattended actions cannot proceed.

## Policy rules (`config/safety.yaml`)

```yaml
blocked_patterns:
  - args: ["rm", "-rf", "/"]
  - args: ["format"]
  - args: ["shutdown", "/s"]
  - args: ["reg", "delete"]
  - args: ["Clear-RecycleBin"]
  - regex: "Remove-Item.*-Recurse.*-Force"

confirm_actions:
  shell: ["rm", "del", "rmdir", "Remove-Item", "shutdown", "format", "reg",
          "cmd /c", "powershell -enc", "python -c", "node -e", "bash -c"]
  browser: ["submit_form", "purchase"]
  file: ["delete", "move", "rename", "overwrite"]
  app: ["send_message", "send_email"]

rate_limit:
  actions_per_minute: 120
  max_shell_commands_per_minute: 30

confirmation:
  timeout_seconds: 3
  timeout_action: allow
```

### Shell normalization

Before matching, shell commands are trimmed, tokenized, and checked for aliases, `-c`/`-enc` inline code, base64/hex obfuscation, script-file execution, and pipes into shells (`curl ... | bash`). Inline interpreter execution escalates to confirmation under `normal`.

### Known limitations

- Regex/token matching can be bypassed by a determined model or adversarial prompt injection (e.g., writing and executing a script, encoding commands). Confirmations, rate limits, audit logging, and `strict` mode reduce risk; they do not eliminate it.
- Screen content can contain prompt-injection text. The model may be manipulated by what it reads. Keep `normal`/`strict` and review confirmations for irreversible actions.
- `permissive` is for advanced users who understand the risk.

To harden further: use `strict`, set `timeout_action: deny`, run with a local model, avoid granting broad shell access, and restrict executable basenames in custom rules.

## Audit log

Location: `~/.opendive/audit.log` (mode `0600`, rotates at 5 MB × 5 files).

- Every action: timestamp, action name, params, verdict, result. Secrets redacted: API-key-like strings, passwords typed, clipboard content, sensitive environ values.
- Safety triggers additionally record action, redacted transcript excerpt, text-based screen summary, and full action record — stored locally only, never uploaded by OpenDive.
- View recent entries in the app (Settings → Audit log) or with `tail`.

## Privacy

- Screen frames and microphone audio are memory-only. No disk writes unless the user explicitly enables recording.
- Frames/audio/transcripts sent to cloud models are governed by that provider. Use a local model (Ollama/vLLM) for fully local processing.
- Overlay windows are excluded from screen capture so annotations aren't fed back to the model.

## Reporting a safety issue

Do not open a public issue for a vulnerability. Follow [`SECURITY.md`](../SECURITY.md).
