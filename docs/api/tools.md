# Tool Schema

These are the normalized tools exposed to models. Provider-native formats are mapped to/from this internal representation by adapters (`src-tauri/src/llm/`). Coordinates are canonical physical pixels (see `act::coords`). Each tool has a `mutates_ui` flag; UI-mutating tools run sequentially with re-observation unless part of a validated batch.

## Tools

| Name | Params | Mutates UI | Safety class (normal) | Notes |
|---|---|---|---|---|
| `click` | `x:int, y:int, button:"left"\|"right"\|"middle"?, count:1\|2?` | yes | allow | Coordinate click; cursor animation respects `mouse_speed` |
| `click_element` | `role?, name?, window?, index?` | yes | allow | Resolves via UIA/AX/AT-SPI then clicks center |
| `drag` | `from_x, from_y, to_x, to_y, duration_ms?` | yes | allow | Cancellable interpolated drag |
| `type` | `text:string` | yes | confirm under strict | Unicode; clipboard-paste fallback |
| `key` | `combo:string` (e.g. `"ctrl+c"`, `"alt+tab"`) | yes | allow (destructive combos confirm) | |
| `scroll` | `x, y, dy, dx?` | yes | allow | Wheel delta; positive `dy` scrolls down |
| `scroll_element` | `role?, name?, window?` | yes | allow | Scrolls element into view |
| `launch_app` | `app:string, args?:string[]` | yes | confirm under strict | Platform launcher |
| `shell` | `command:string, shell:"powershell"\|"bash"\|"zsh", timeout_ms?` | no | policy-dependent | Blocked patterns / confirm inline code; process group kill |
| `browser` | `action:"goto"\|"click"\|"read"\|"fill"\|"wait", url?, selector?, value?, timeout_ms?` | yes | navigation allow; submit/purchase confirm | Playwright sidecar |
| `uia` | `action:"list_windows"\|"find"\|"invoke"\|"read"\|"set_text"\|"focus", window?, role?, name?, element_id?, text?` | yes | allow (invoke confirm if destructive) | Sidecar |
| `file` | `action:"move"\|"copy"\|"delete"\|"rename", src, dst?` | no | delete/move/rename/overwrite confirm | Confirmation required |
| `clipboard` | `action:"read"\|"write", text?` | no | allow | Read result shown to model |
| `wait` | `ms:int` | no | allow | Cancel-aware timer |
| `wait_until` | `condition:"element"\|"window_title"\|"text", role?, name?, window?, value?, timeout_ms?` | no | allow | Polls observer |
| `ocr` | `x,y,w,h` | no | allow | Sidecar OCR fallback |
| `ask_user` | `question:string` | no | allow | Pauses loop; answer returned as tool result |
| `done` | `summary:string` | no | allow | Ends session |

## JSON schema (internal)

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
    {"name": "browser", "params": {"action": "goto|click|read|fill|wait", "url": "string?", "selector": "string?", "value": "string?", "timeout_ms": "int?"}, "mutates_ui": true},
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

## Results and errors

Tool results are returned to the model as structured JSON:

- Success: `{"ok": true, ...tool-specific fields}`
- Denied/blocked: `{"ok": false, "error": "denied_by_user" | "blocked_by_policy" | "timeout_denied", "reason": "..."}`
- Failure: `{"ok": false, "error": "execution_failed", "message": "..."}`

The model sees failures and may retry or choose another action (FR-PLAN-06).

## Execution rules

- Tool call arguments are fully assembled and schema-validated before dispatch; partial JSON is never executed.
- Default `actions_per_plan = 1`: after each UI-mutating action the loop re-observes the screen.
- Batch/parallel execution is limited to validated non-conflicting, read-only or independent calls.
- Every call passes `safety::gate` before execution. See `docs/guides/safety-guide.md`.
