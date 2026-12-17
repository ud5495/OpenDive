#!/usr/bin/env bash
# Build the sidecar and Tauri bundles for a target triple.
#
# Usage: scripts/build-all.sh [target-triple] [extra cargo tauri build args...]
# Examples:
#   scripts/build-all.sh x86_64-unknown-linux-gnu --bundles deb,appimage
#   scripts/build-all.sh x86_64-pc-windows-msvc --bundles msi,nsis
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HOST="$(rustc -vV | sed -n 's/^host: //p')"
TARGET="${1:-$HOST}"
if [ "$#" -gt 0 ]; then
  shift
fi

bash "$ROOT/scripts/build-sidecar.sh" "$TARGET"

cd "$ROOT"
if ! command -v cargo-tauri >/dev/null 2>&1 && ! cargo tauri --version >/dev/null 2>&1; then
  echo "note: Tauri CLI not found. Install it with:" >&2
  echo "  cargo install tauri-cli --version '^2' --locked" >&2
  exit 1
fi

exec cargo tauri build --target "$TARGET" "$@"
