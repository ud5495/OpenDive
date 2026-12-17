# Sidecar JSON-RPC Protocol

Transport: newline-delimited JSON-RPC 2.0 over **stdin/stdout**. All logs go to **stderr**. The Rust supervisor is the only client. Requests may be answered out of order; match by `id`.

## Request

```json
{"jsonrpc":"2.0","id":1,"method":"uia.find","params":{"window":"Chrome","role":"button","name":"Submit"}}
```

- `id`: string or integer, required.
- `method`: dotted name, required.
- `params`: object, optional (default `{}`).
- Optional `timeout_ms` in params; dispatcher returns a timeout error if exceeded.

## Response

Success:

```json
{"jsonrpc":"2.0","id":1,"result":{"found":true,"x":400,"y":300,"rect":[380,280,420,320],"element_id":"win:Chrome|btn:Submit|0"}}
```

Error:

```json
{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"method not found: uia.nope"}}
```

Error codes: `-32700` parse error, `-32600` invalid request, `-32601` method not found, `-32602` invalid params, `-32000` handler/runtime error, `-32001` timeout.

## Methods

| Method | Params | Result | Platform |
|---|---|---|---|
| `sys.ping` | — | `{"pong":true,"version":"..."}` | all |
| `uia.list_windows` | — | `{"windows":[{"title","handle","pid"?}]}` | all |
| `uia.find` | `window?, role?, name?, index?` | `{"found":bool,"x","y","rect":[l,t,r,b],"element_id"?}` | all |
| `uia.invoke` | `element_id` | `{"ok":true}` | all |
| `uia.read` | `element_id` | `{"text":"..."}` | all |
| `uia.set_text` | `element_id, text` | `{"ok":true}` | all |
| `uia.focus` | `element_id` | `{"ok":true}` | all |
| `browser.goto` | `url, timeout_ms?` | `{"ok":true,"url":"..."}` | all |
| `browser.click` | `selector, timeout_ms?` | `{"ok":true}` | all |
| `browser.read` | `selector` | `{"text":"..."}` | all |
| `browser.fill` | `selector, value` | `{"ok":true}` | all |
| `browser.wait` | `selector?, url?, timeout_ms?` | `{"ok":true}` | all |
| `ocr.read` | `x,y,w,h` | `{"text":"...","confidence"?:number}` | all |

Coordinates in sidecar results are in the canonical coordinate space used by the Rust core (see `docs/codebase-map.md`, `act::coords`). Backends must convert from platform coordinates before returning rects.

## Dispatch behavior

- Handlers run in a thread pool (`OPENDIVE_SIDECAR_WORKERS`, default 4).
- Playwright and UI-automation handlers are serialized with per-backend locks.
- A `$/cancel` notification with `{"id": <request id>}` is accepted; handlers that poll cancellation should abort where possible.
- Unknown methods return `-32601`; bad params return `-32602`; handler exceptions return `-32000` with the exception message (no stack traces unless `OPENDIVE_SIDECAR_DEBUG=1`).
- Heartbeat: Rust sends `sys.ping` every 10s; if the sidecar misses repeated pings or exits, the supervisor restarts it with exponential backoff.

## Adding a method

1. Implement the handler in the appropriate `sidecar/src/*.py` module.
2. Register it in `HANDLERS` in `sidecar/src/dispatch.py`.
3. Add a test in `sidecar/tests/test_dispatch.py`.
4. Add the Rust caller in `src-tauri/src/sidecar/` and update this document.
