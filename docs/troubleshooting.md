# Troubleshooting

## App won't start / blank window

- Ensure Node 20+ and Rust stable are installed.
- Run `npm ci` then `npm run tauri dev`.
- Linux: install `libwebkit2gtk-4.1-dev libx11-dev libxtst-dev libasound2-dev patchelf`.
- Windows: install WebView2 runtime and VS Build Tools.
- Check the terminal output and webview devtools (right-click → Inspect in dev builds).

## Sidecar issues

Test the sidecar directly:

```bash
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"sys.ping","params":{}}' | python3 sidecar/main.py
```

Expected: `{"jsonrpc": "2.0", "id": 1, "result": {"pong": true, ...}}`.

- `ModuleNotFoundError`: activate your venv and `pip install -r sidecar/requirements.txt`.
- Sidecar exits immediately: run with `OPENDIVE_SIDECAR_DEBUG=1` and read stderr.
- If the sidecar crashes repeatedly, the supervisor backs off and surfaces an error; check `~/.opendive/audit.log` and the terminal.
- Built binary missing: run `bash scripts/build-sidecar.sh <target-triple>` so `src-tauri/binaries/opendive-sidecar-<triple>` exists.

## macOS permissions

- **Screen Recording** required for capture; toggle in System Settings → Privacy & Security → Screen Recording. Quit and reopen after granting.
- **Accessibility** required for input injection; add OpenDive in Privacy & Security → Accessibility.
- **Microphone** for voice. Denied by default; grant in onboarding.
- If clicks don't work, confirm the app is enabled under Accessibility and restart it.

## Linux / Wayland

- OpenDive's supported Linux path is **X11**. On Wayland, screen capture requires portal consent, input injection and global overlays are limited or unavailable.
- Pick "Ubuntu on Xorg" / an X11 session at the login screen.
- `.deb` deps: `libwebkit2gtk-4.1-0 libx11-6 libxtst6 libasound2 xdg-utils`.

## Wrong click positions / scaling

- Mixed-DPI or multi-monitor setups rely on `act::coords::CoordinateMapper`. If clicks land off-target, note your monitor layout and scaling in a bug report (include OS + scale factors).
- Update to the latest build; run `cargo test coords` to verify mapping fixtures.

## Confirmation dialog behavior

- Default is Skydive-style: a 3-second countdown, then the action proceeds if unanswered. Click **Deny** to cancel.
- Want timeout to cancel? Use **Strict** safety level or set `confirmation.timeout_action: deny` in Settings/`~/.opendive/config.yaml`.
- `timeout_seconds: 0` waits indefinitely for an answer.

## Model errors / fallback

- Check the API key env var exists and is valid for the selected profile.
- 401/403: key missing or wrong provider; 429: rate limit — the router may retry/fallback per `fallback_chain`.
- Capability mismatch (no vision/tools/realtime): router skips incompatible fallback entries; check `config/models.yaml`.
- Local Ollama: verify `curl http://localhost:11434/api/tags` and that the model supports vision/tools.

## Browser tool

- On first use the browser may download Chromium (with consent) into the Playwright cache; if you only want the existing Chrome, choose attach mode.
- Default mode uses `~/.opendive/browser-profile`; delete it to reset the browser session.
- Attach mode requires Chrome launched with `--remote-debugging-port=<port>`. It binds loopback only and is opt-in; an already-running Chrome without the flag cannot be attached — OpenDive explains and offers a helper restart.

## High CPU / memory / cost

- Lower `capture.fps` (e.g., 5), `max_image_dimension`, or `jpeg_quality` in Settings/user config.
- Lower `agent.history_actions`.
- Set `agent.session_budget_usd` to cap spend; use a local model for cost-free runs.
- Ensure you're on the latest build (encoded ring buffer should stay a few MB).

## Reset local state

Remove `~/.opendive/` to reset config overrides, browser profile, and audit log (settings reset to defaults). This is local data only — nothing in the repo.

## Still stuck?

Open a Discussions question with OS/version, logs (redact secrets/screen content), and steps to reproduce. Security issues: follow [`../SECURITY.md`](../SECURITY.md).
