#!/usr/bin/env bash
# Local development launcher: installs npm dependencies if needed, activates
# a local .venv when present, then runs `tauri dev` (which starts Vite via
# tauri.conf.json's beforeDevCommand).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [ -d .venv ]; then
  # shellcheck disable=SC1091
  source .venv/bin/activate
fi

if [ ! -d node_modules ]; then
  if [ -f package-lock.json ]; then
    npm ci
  else
    npm install
  fi
fi

exec npm run tauri -- dev "$@"
