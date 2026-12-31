#!/bin/bash
# Starts the Thula.app that build.sh has made, on a machine where nobody can answer macOS: the
# program in memory, its commands, the file that starts it with the session, and the window.
# Not on a Mac in use: it takes the settings of the real one.
#
#   packaging/macos/check.sh [Thula.dmg]     the one in this disk image
set -euo pipefail
cd "$(dirname "$0")/../.."
[[ -n ${CI-} ]] || { echo "only on a machine made for this" >&2; exit 1; }
app="$PWD/target/macos/Thula.app"
if [[ -n ${1-} ]]; then
  in="$(mktemp -d)"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$in" "$1"
  mkdir -p target/macos
  rm -rf "$app"
  ditto "$in/Thula.app" "$app"
  hdiutil detach -quiet "$in"
fi
thula="$app/Contents/MacOS/Thula"
seen="$PWD/target/macos/check"
log=~/Library/Logs/thula/thula.log
agent=~/Library/LaunchAgents/com.dppst.thula.plist
mkdir -p "$seen"
keep() {
  cp "$log" "$seen/" || true
  cp ~/Library/Logs/DiagnosticReports/*hula* "$seen/" 2>/dev/null || true
  cat "$log" || true
}
trap keep EXIT

wait_for() {
  for _ in $(seq 50); do if "${@:2}" >/dev/null 2>&1; then echo "ok: $1"; return; fi; sleep 0.2; done
  echo "FAILED: $1" >&2; exit 1
}
in_memory() { pgrep -f "$thula daemon"; }
gone() { ! in_memory; }
with_window() { pgrep -fx "$thula"; }

# Nothing that this macOS does not have may be asked of it.
otool -L "$thula"

# As a double-click: the program in memory, and the window.
open "$app"
wait_for "the program in memory runs" in_memory
wait_for "it answers" "$thula" history
wait_for "the window is open" with_window
wait_for "it will start with the session" test -f "$agent"
plutil -lint "$agent"
sleep 2
screencapture -x "$seen/window.png" || true
with_window >/dev/null || { echo "FAILED: the window has closed by itself" >&2; exit 1; }

# A second time: the window that is there.
"$thula" window
"$thula" vocab add Thula "tula"
"$thula" vocab | grep Thula

"$thula" quit
wait_for "it stops when asked" gone
pkill -fx "$thula" || true
if ls ~/Library/Logs/DiagnosticReports/*hula* 2>/dev/null; then echo "FAILED: a crash" >&2; exit 1; fi
