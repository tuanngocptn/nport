#!/usr/bin/env bash
# Checks a built disk image holds what the window promises: the app (signed, intact), an Applications
# link, the background and Finder's layout. Run by desktop-build.yml's macOS job.
#
#   test-dmg.sh <file.dmg>
set -euo pipefail

dmg=$1
check() { if eval "$1"; then echo "ok: $2"; else echo "::error::FAILED: $2"; exit 1; fi; }

hdiutil verify "$dmg" >/dev/null 2>&1
echo "ok: checksum"
mount=$(mktemp -d)
hdiutil attach -nobrowse -readonly -mountpoint "$mount" "$dmg" >/dev/null
trap 'hdiutil detach "$mount" -quiet || true' EXIT

app=$(find "$mount" -maxdepth 1 -name '*.app' | head -1)
check '[ -n "$app" ]' "an app at the root ($(basename "${app:-none}"))"
check 'codesign --verify --strict "$app"' "its signature is intact inside the image"
check '[ "$(readlink "$mount/Applications")" = /Applications ]' "an Applications link"
check '[ -f "$mount/.DS_Store" ]' "Finder's layout (.DS_Store)"
check '[ -f "$mount/.background.tiff" ]' "the background picture"
