#!/bin/bash
# Whether macOS would open this Thula.dmg, and the Thula in it, on the Mac of somebody who has
# just downloaded it.
#
#   packaging/macos/signed.sh Thula.dmg
set -euo pipefail
image="$1"
in="$(mktemp -d)"
trap 'hdiutil detach -quiet "$in" 2>/dev/null || true; rmdir "$in" 2>/dev/null || true' EXIT
xcrun stapler validate "$image"
spctl --assess --type open --context context:primary-signature --verbose=2 "$image"
hdiutil attach -quiet -nobrowse -readonly -mountpoint "$in" "$image"
codesign --verify --deep --strict "$in/Thula.app"
spctl --assess --type exec --verbose=2 "$in/Thula.app"
# The microphone stays silent without the first, and Apple refuses without the second.
codesign -d --entitlements - --xml "$in/Thula.app" 2>/dev/null | grep -q com.apple.security.device.audio-input
codesign -dvv "$in/Thula.app" 2>&1 | grep -E 'flags=.*runtime|^Authority=Developer ID Application|^Timestamp|^TeamIdentifier'
