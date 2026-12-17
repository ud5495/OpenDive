# Integration tests

Planned home for Rust-level integration tests that use the fake seams built into the scaffold:

- `capture::screen::ScreenSource` fake producing encoded frames
- `act::input::InputSink` fake recording injected clicks/keys
- `llm::{TurnSession, RealtimeSession}` scripted fakes for tool-call sequences
- `safety::{policy, confirm}` regression cases for block → confirm → allow/deny/timeout flows
- `sidecar::rpc` round-trips against `python3 sidecar/main.py` (skipped when Python is unavailable)

For now, pure-module integration-style tests live next to the code (`src-tauri/src/tests.rs` and
`#[cfg(test)]` modules) and run with `cargo test` from `src-tauri/`.

Invariants covered here:

1. Coordinates stay canonical physical pixels until `act::coords::CoordinateMapper`.
2. Cancellation reaches every action; shell kills the process group.
3. Frames/audio never touch disk.
4. Every action goes through `safety::gate`.
5. Capture ring and history are bounded.
