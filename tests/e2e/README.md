# End-to-end tests

Opt-in desktop flows that drive the real OpenDive app with a real model/desktop.
They are **not** run in default CI because they need OS permissions (Screen
Recording, Accessibility, input monitoring), a display server, and model/API keys.

Planned coverage (Phases 1–4, see `plan.md`):

| Flow | Checks |
|---|---|
| Start a simple task | capture → model plan → click/type → history updated → `done` |
| Confirmation | destructive action shows modal; Deny cancels; timeout follows `timeout_action` (normal `allow`, strict `deny`) |
| Panic stop | `stop_task` / hotkey / double-Esc cancels mid-action and kills shell children |
| Sidecar | Playwright browser op over JSON-RPC; sidecar crash is restarted on next call |
| Overlay | draw op rendered, click-through, excluded from capture where supported |
| Voice | push-to-talk → STT → task start (when a provider is configured) |

Provide fixtures and environment variables via a local, gitignored config; never
commit API keys, screen recordings, or captured user data.
