# Changelog

All notable changes to OpenDive are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
versioning follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- v0.2 specification and project plan (`plan.md`): architecture, transport split (realtime vs turn-based), safety model, testing, roadmap, open-source workflow.
- Public repository scaffold: README, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, MAINTAINERS, docs, issue/PR templates, CI/release workflows.
- `INSTALL.md`: system dependencies and build-from-source instructions, including `libwebkit2gtk-4.1-dev` and the other Tauri Linux packages.
- Sidecar JSON-RPC scaffold (async dispatcher, heartbeat, echo/ping, browser/uia/ocr stubs).
- Rust core scaffold: config, sidecar RPC client, agent loop skeleton, safety policy/confirm/audit/rate-limit modules, coordinate mapper, frontend IPC commands.
- Shell executor (`act/shell.rs`): runs commands in their own process group, captures stdout/stderr, decodes UTF-8/UTF-16LE output, and kills the whole process tree on timeout or cancellation.
- OpenAI adapter (`llm/openai.rs`): Chat Completions `TurnSession` supporting text, base64 JPEG images, function tools, tool-call/result history and usage mapping, with `OPENAI_BASE_URL` support for OpenAI-compatible endpoints.
- React + TypeScript + Vite UI shell: chat panel, history, status bar, settings, confirm dialog, onboarding, overlay placeholder.
- Config templates: `config/models.yaml`, `config/safety.yaml`.
- Packaging scaffolds for Windows (Tauri WiX/NSIS), Linux (`nfpm.yaml`, desktop entry), macOS (`Info.plist`, entitlements, notarization script).

### Security
- Confirmation default is Skydive-style: visible 3s countdown, then proceed unless Deny is clicked. `strict` denies on timeout. Both audited.

## [0.1.0] - TBD

- First alpha release. (placeholder)
