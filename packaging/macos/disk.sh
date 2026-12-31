#!/bin/bash
# Makes the disk image that people download: Thula is dragged onto the folder next to it.
#
#   packaging/macos/disk.sh Thula.app Thula.dmg
set -euo pipefail
app="$1" image="$2"
disk="$(mktemp -d)"
trap 'rm -rf "$disk"' EXIT
ditto "$app" "$disk/Thula.app"
ln -s /Applications "$disk/Applications"
hdiutil create -quiet -volname Thula -srcfolder "$disk" -ov -format UDZO "$image"
