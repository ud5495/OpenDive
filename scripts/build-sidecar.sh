#!/usr/bin/env bash
# Build the Python sidecar with PyInstaller and copy the single-file binary
# to src-tauri/binaries/opendive-sidecar-<target-triple>[.exe], where Tauri's
# externalBin expects it.
#
# Usage: scripts/build-sidecar.sh [target-triple]
#
# PyInstaller cannot cross-compile: run this on each target OS/arch.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HOST="$(rustc -vV | sed -n 's/^host: //p')"
TARGET="${1:-$HOST}"

os_family() {
  case "$1" in
    *windows*) echo "windows" ;;
    *darwin*) echo "macos" ;;
    *linux*) echo "linux" ;;
    *) echo "$1" ;;
  esac
}

if [ "$(os_family "$HOST")" != "$(os_family "$TARGET")" ]; then
  echo "error: PyInstaller cannot cross-compile ($HOST -> $TARGET). Run on a matching runner." >&2
  exit 1
fi

PYTHON="${OPENDIVE_PYTHON:-}"
if [ -z "$PYTHON" ]; then
  if [ -x "$ROOT/.venv/bin/python" ]; then
    PYTHON="$ROOT/.venv/bin/python"
  elif [ -x "$ROOT/.venv/Scripts/python.exe" ]; then
    PYTHON="$ROOT/.venv/Scripts/python.exe"
  elif [ "$(os_family "$HOST")" = "windows" ]; then
    PYTHON="python"
  else
    PYTHON="python3"
  fi
fi

EXE_EXT=""
if [ "$(os_family "$TARGET")" = "windows" ]; then
  EXE_EXT=".exe"
fi

echo "==> building sidecar for $TARGET with $PYTHON"
(
  cd "$ROOT/sidecar"
  "$PYTHON" -m PyInstaller --noconfirm --clean \
    --distpath "$ROOT/sidecar/dist" \
    --workpath "$ROOT/sidecar/build" \
    pyinstaller.spec
)

OUT_DIR="$ROOT/src-tauri/binaries"
mkdir -p "$OUT_DIR"
OUT="$OUT_DIR/opendive-sidecar-${TARGET}${EXE_EXT}"
cp "$ROOT/sidecar/dist/opendive-sidecar${EXE_EXT}" "$OUT"
chmod +x "$OUT" 2>/dev/null || true
echo "sidecar built: $OUT"
