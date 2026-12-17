# Plugin & Extension Guide

OpenDive is designed to be extended in four places: model adapters, tools, sidecar methods, and (Phase 5) user plugins loaded from `~/.opendive/plugins/`. This guide shows how to add each, with the files to touch. See also [`docs/api/tools.md`](../api/tools.md) and [`docs/api/sidecar.md`](../api/sidecar.md).

## Add a model adapter

1. Create `src-tauri/src/llm/<provider>.rs`.
2. Implement the traits in `src-tauri/src/llm/mod.rs` / `base.rs`:
   - `capabilities() -> Vec<Capability>` (`Vision`, `Tools`, `Streaming`, `Realtime`, `NativeAudio`)
   - `TurnSession::plan(request) -> stream of tool calls / text` (minimum viable adapter)
   - Optional `RealtimeSession::connect(...)` for persistent streaming
3. Normalize provider messages/images/tool calls to/from the internal types in `llm/base.rs`. Assemble streamed tool-call deltas completely before returning actions.
4. Register the adapter in `llm/router.rs` (provider name → constructor) and add a logical profile in `config/models.yaml`:
   ```yaml
   models:
     myprovider:
       adapter: myprovider
       provider_model: "${MYPROVIDER_MODEL}"
       api_key_env: MYPROVIDER_API_KEY
       transport: turn
       capabilities: [vision, tools, streaming]
       latency_tier: default
   ```
5. Add fixture-based tests (recorded/trimmed responses; no live network in CI).
6. Update [`docs/models.md`](../models.md).

Keys: read from env or the OS secure store; never log or persist them in plaintext. The router handles retries and capability-aware fallback.

## Add a tool

1. Define the tool name, params, result shape, and `mutates_ui` flag in the internal tool schema (`src-tauri/src/llm/base.rs` and `docs/api/tools.md`).
2. Implement execution in:
   - Rust: `src-tauri/src/act/<module>.rs` for local actions, or
   - Sidecar: `sidecar/src/<backend>.py` + register in `HANDLERS` (`sidecar/src/dispatch.py`) and add a Rust RPC wrapper in `src-tauri/src/sidecar/`.
3. Dispatch it from the executor in `src-tauri/src/agent/loop.rs` (or `act/mod.rs`).
4. Classify it in `config/safety.yaml`: blocked pattern, confirm category, or allowed. **Every action must pass `safety::gate` before execution.**
5. Add tests: policy behavior, coordinate conversion if positional, sidecar dispatch if applicable, loop cancellation.
6. Update `docs/api/tools.md` and `docs/codebase-map.md`.

Rules:

- Coordinates must be canonical physical pixels; never pass raw platform coordinates to tools.
- Long-running operations must accept a cancel token and respect timeouts.
- Never write screen/audio data to disk.
- Tool results returned to the model should be small JSON; redact secrets.

## Add a sidecar method

1. Add the handler in the right module (`uia.py`/`ax.py`/`atspi.py`/`browser.py`/`ocr.py`): `def my_method(params) -> dict`.
2. Register in `HANDLERS` in `sidecar/src/dispatch.py` as `"group.method": handler`.
3. Validate params; raise `ValueError` for invalid params (mapped to `-32602`). Keep logs on stderr.
4. Add a Rust caller in `src-tauri/src/sidecar/rpc.rs` or module wrapper.
5. Add tests in `sidecar/tests/test_dispatch.py` with a stub backend for CI (no real GUI dependencies).
6. Document in `docs/api/sidecar.md`.

Backend locks: Playwright and UI-automation calls are serialized per backend; don't hold locks across unrelated slow work.

## Add a browser helper

Browser automation lives only in `sidecar/src/browser.py` (Playwright). Default mode uses a persistent profile at `~/.opendive/browser-profile` (mode 0700). Opt-in attach mode connects over CDP to a Chrome started with `--remote-debugging-port=<loopback random port>`; never bind to non-loopback addresses and close the connection when the session ends.

## User plugins (Phase 5)

Planned: manifest-based custom tools/adapters under `~/.opendive/plugins/<name>/`:

```
~/.opendive/plugins/my-tool/
├── plugin.yaml        # name, version, tools, permissions, entrypoint
└── handler.py         # executed by the sidecar in an explicit opt-in context
```

Loading is opt-in, disabled by default, and requires user confirmation. Plugins are not loaded from the repository, and never run at startup until enabled in Settings. Full spec lands in Phase 5; open a Discussion before implementing.

## Docs checklist for any extension

- [ ] `docs/api/tools.md` / `docs/api/sidecar.md` / `docs/models.md` updated
- [ ] `docs/codebase-map.md` "where to change X" still accurate
- [ ] Tests added and CI green
- [ ] No secrets, no local `.brain/`/`.skills/` files in the diff
