#!/bin/bash
# Installs the package that build.sh has made on a system where nothing of it was built, starts the
# program in memory without any desktop, and removes the package.
#
#   packaging/linux/check.sh PACKAGE.deb
#
# Not on a computer in use: it takes the settings of the real Thula.
set -euo pipefail
[[ -n ${CI-} ]] || { echo "only on a machine made for this" >&2; exit 1; }
package=$(realpath "${1:?the package}")
export XDG_RUNTIME_DIR=$(mktemp -d) DEBIAN_FRONTEND=noninteractive
log=~/.local/state/thula/thula.log
trap 'cat "$log" || true' EXIT

wait_for() {
  for _ in $(seq 100); do if "${@:2}" >/dev/null 2>&1; then echo "ok: $1"; return; fi; sleep 0.2; done
  echo "FAILED: $1" >&2; exit 1
}
in_memory() { [[ -S $XDG_RUNTIME_DIR/thula/socket ]] && thula history; }
# This system may not have pgrep.
running() { ls -l /proc/[0-9]*/exe 2>/dev/null | grep -F ' /usr/bin/thula'; }
gone() { ! running; }
other() { running | grep -v deleted | grep -v "/proc/$1/"; }

apt-get update -qq
# Without what is only recommended: Thula starts on a computer without Vulkan.
apt-get install -qq -y --no-install-recommends "$package" >/dev/null
for file in /usr/bin/thula /usr/lib/thula/*.so*; do
  case $file in *vulkan*) continue ;; esac
  if ldd "$file" | grep 'not found'; then echo "FAILED: $file" >&2; exit 1; fi
done
if ldd /usr/bin/thula | grep vulkan; then echo "FAILED: Vulkan has become necessary" >&2; exit 1; fi

thula vocab add Thula tula
thula vocab | grep Thula
thula daemon & old=$!
wait_for "the program in memory answers" in_memory
grep -q '^TryExec=/usr/bin/thula$' ~/.config/autostart/thula.desktop
echo "ok: it will start with the session"

# The same version once more is a new file too: the program in memory leaves its place to it.
apt-get install -qq -y --reinstall --no-install-recommends "$package" >/dev/null
wait_for "the new version takes over" other $old
wait_for "it answers" in_memory
if running | grep "/proc/$old/"; then echo "FAILED: the old one is still there" >&2; exit 1; fi

apt-get remove -qq -y thula >/dev/null
wait_for "it stops once it is removed" gone
[[ ! -e /usr/lib/thula && ! -e /usr/share/gnome-shell/extensions/thula@dppst.com ]]
echo "ok: nothing is left"
