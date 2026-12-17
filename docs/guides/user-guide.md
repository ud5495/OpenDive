# User Guide

## What OpenDive does

OpenDive lets you control your computer by describing a task in natural language (typed or spoken). It observes your screen, plans steps with the AI model you choose, acts with your permission, and shows what it is doing on an overlay. You can interrupt it at any time.

## Install

### Windows 10/11 (x64, ARM64)

1. Download the latest `.msi` or `-setup.exe` from Releases.
2. Run the installer and launch **OpenDive** from the Start menu.
3. No administrator elevation is required for normal use.

### macOS 13+ (Intel, Apple Silicon)

1. Download the `.dmg` for your Mac from Releases and drag OpenDive to Applications.
2. Launch OpenDive and follow onboarding to grant permissions in **System Settings → Privacy & Security**:
   - **Screen Recording** (to see the screen)
   - **Accessibility** (to click and type on your behalf)
   - **Microphone** (only if you use voice)
4. Quit and reopen after granting permissions.

### Linux (x64, X11)

1. Download the `.deb` (Debian/Ubuntu) or `.AppImage` from Releases.
2. Install: `sudo apt install ./OpenDive_*.deb` or `chmod +x OpenDive_*.AppImage && ./OpenDive_*.AppImage`.
3. **Use an X11 session.** Wayland is experimental and has limited capture/input/overlay support. On Ubuntu 24.04 you can pick "Ubuntu on Xorg" at the login screen.

## First run

1. **Model profile:** open Settings and choose a profile (`default`, `fastest`, or custom). Add your API key, or select a local Ollama endpoint.
2. **Safety level:** `normal` is the default. `strict` confirms more actions and denies on confirmation timeout. `permissive` allows more.
3. **Hotkeys:** default `Ctrl+Shift+Space` toggles a session, `Ctrl+Shift+Escape` is panic stop, `Ctrl+Shift+O` toggles the overlay. `Esc Esc` while a session is active also stops it.
4. **Mouse speed:** `slow` animates the cursor so you can track it; `fast` jumps directly.

## Using a session

- Type a task in the chat box or use voice. Press start or the toggle hotkey.
- The overlay highlights elements the agent is about to use and shows the cursor path and text bubbles.
- **Interrupt any time:** move the mouse, click, press `Esc` twice, click the on-screen stop button, or press the panic hotkey. User input always wins.
- **Confirmations:** before destructive actions (deleting files, sending messages, purchases, form submits), a dialog appears with a countdown. By default (Skydive-style), the action proceeds when the countdown ends unless you click **Deny**. Under `strict`, doing nothing cancels the action. **Allow-session** applies to that same action for the rest of the session.
- **History:** the History panel lists actions, results, and timestamps.

## Safety levels

| Level | Behavior |
|---|---|
| `strict` | Confirms every shell/type/file/launch; blocks dangerous patterns; confirmation timeout **denies** |
| `normal` (default) | Blocks high-risk patterns; confirms destructive actions, inline interpreter code, sends/purchases/submits; Skydive-style countdown proceeds on timeout |
| `permissive` | Allows most actions; hard-blocked patterns and rate limits still apply |

## Privacy

- Screen frames and microphone audio are kept in memory only; never written to disk by default.
- Audit records are stored locally at `~/.opendive/audit.log` (mode 0600) with sensitive fields redacted. Safety-flagged actions additionally record a redacted transcript excerpt and text screen summary locally.
- Frames, audio, or transcripts sent to a cloud model are handled by that provider. Use a local model (Ollama/vLLM) for full local processing.

## Uninstall

- **Windows:** Settings → Apps → OpenDive → Uninstall.
- **macOS:** quit OpenDive, move it from Applications to Trash; optionally remove `~/.opendive`.
- **Linux:** `sudo apt remove opendive` or delete the AppImage. Remove `~/.opendive` to clear local config, browser profile, and audit logs.

More help: [`troubleshooting.md`](../troubleshooting.md), [`models.md`](../models.md), [`guides/safety-guide.md`](safety-guide.md).
