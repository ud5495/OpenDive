#!/usr/bin/env bash
# Sign and notarize a built OpenDive macOS app bundle and DMG(s).
#
# Usage:
#   packaging/macos/sign_notarize.sh path/to/OpenDive.app [path/to/OpenDive.dmg ...]
#
# Required env:
#   APPLE_SIGNING_IDENTITY  "Developer ID Application: ..." certificate name
#   APPLE_TEAM_ID           10-character Apple team id
# Optional (enables notarization):
#   APPLE_ID                Apple ID email
#   APPLE_PASSWORD          App-specific password (or use a keychain profile)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ENTITLEMENTS="$ROOT/packaging/macos/entitlements.plist"

if [ "$#" -lt 1 ]; then
  echo "usage: $0 <OpenDive.app> [artifacts...]" >&2
  exit 2
fi
: "${APPLE_SIGNING_IDENTITY:?set APPLE_SIGNING_IDENTITY (Developer ID Application certificate)}"
: "${APPLE_TEAM_ID:?set APPLE_TEAM_ID}"

APP="$1"
shift

if [ ! -d "$APP" ]; then
  echo "app bundle not found: $APP" >&2
  exit 1
fi

if [ ! -f "$ROOT/src-tauri/Info.plist" ]; then
  echo "note: copying Info.plist template to src-tauri/Info.plist (needed before the next tauri build)" >&2
  cp "$ROOT/packaging/macos/Info.plist" "$ROOT/src-tauri/Info.plist"
fi

echo "==> signing $APP"
codesign --force --deep --options runtime --timestamp \
  --entitlements "$ENTITLEMENTS" \
  --sign "$APPLE_SIGNING_IDENTITY" "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"

if [ -z "${APPLE_ID:-}" ] || [ -z "${APPLE_PASSWORD:-}" ]; then
  echo "note: APPLE_ID/APPLE_PASSWORD not set; skipping notarization" >&2
  exit 0
fi

notarize() {
  local artifact="$1"
  echo "==> notarizing $artifact"
  xcrun notarytool submit "$artifact" \
    --apple-id "$APPLE_ID" \
    --team-id "$APPLE_TEAM_ID" \
    --password "$APPLE_PASSWORD" \
    --wait
  xcrun stapler staple "$artifact"
}

if [ "$#" -eq 0 ]; then
  zip_path="$(mktemp -t opendive-notarize).zip"
  ditto -c -k --keepParent "$APP" "$zip_path"
  notarize "$zip_path"
  rm -f "$zip_path"
  xcrun stapler staple "$APP"
else
  for artifact in "$@"; do
    notarize "$artifact"
  done
fi
