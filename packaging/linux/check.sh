#!/bin/bash
# Installs the package that build.sh has made on a system where nothing of it was built, starts the
# program in memory without any desktop, and removes the package.
#
#   packaging/linux/check.sh PACKAGE.deb
#   packaging/linux/check.sh PKGBUILD       on Arch Linux, with the .deb next to it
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
# This system may not have pgrep. "ls" fails on dead processes, which stay in the containers of GitHub.
running() { (ls -l /proc/[0-9]*/exe 2>/dev/null || true) | grep -F ' /usr/bin/thula'; }
gone() { ! running; }
other() { running | grep -v deleted | grep -v "/proc/$1/"; }

if [[ $package = *.deb ]]; then
  apt-get update -qq
  # Without what is only recommended: Thula starts on a computer without Vulkan.
  put() { apt-get install -qq -y --reinstall --no-install-recommends "$package" >/dev/null; }
  take_away() { apt-get remove -qq -y thula >/dev/null; }
else
  pacman -Syu --noconfirm >/dev/null
  # It refuses to work as root. It takes the .deb that is in its folder, and downloads nothing.
  useradd -m maker
  work=$(mktemp -d)
  version=$(source "$package" && echo "$pkgver")
  cp "$package" "$work"
  cp "${package%/*}/thula_amd64.deb" "$work/thula-$version.deb"
  chown -R maker "$work"
  needs=$(source "$package" && printf '%s\n' "${depends[@]}")
  pacman -S --noconfirm --needed --asdeps $needs >/dev/null
  (cd "$work" && runuser -u maker -- makepkg)
  put() { pacman -U --noconfirm "$work"/thula-bin-*.pkg.tar.* >/dev/null; }
  take_away() { pacman -R --noconfirm thula-bin >/dev/null; }
fi
put
for file in /usr/bin/thula /usr/lib/thula/*.so*; do
  case $file in *vulkan*) continue ;; esac
  if ldd "$file" | grep 'not found'; then echo "FAILED: $file" >&2; exit 1; fi
done
if [[ $package != *.deb ]]; then
  # What Thula asks of Omarchy, which is not here.
  mkdir -p /usr/share/omarchy
  for name in omarchy-shell omarchy-plugin-enable omarchy-dictation-use omarchy-restart-hyprctl; do
    printf '#!/bin/bash\necho "${0##*/} $*" >> /tmp/omarchy\n' > "/usr/local/bin/$name"
    chmod +x "/usr/local/bin/$name"
  done
  echo 'mkdir -p ~/.config/omarchy/defaults && echo "$1" > ~/.config/omarchy/defaults/dictation' >> /usr/local/bin/omarchy-dictation-use
fi
if ldd /usr/bin/thula | grep vulkan; then echo "FAILED: Vulkan has become necessary" >&2; exit 1; fi

thula vocab add Thula tula
thula vocab | grep Thula
thula daemon & old=$!
wait_for "the program in memory answers" in_memory
grep -q '^TryExec=/usr/bin/thula$' ~/.config/autostart/thula.desktop
echo "ok: it will start with the session"
if [[ $package != *.deb ]]; then
  wait_for "the keys of Omarchy start Thula" grep -qx thula ~/.config/omarchy/defaults/dictation
  diff -r /usr/share/thula/omarchy ~/.config/omarchy/plugins/toorop.thula
  [[ $(cat /tmp/omarchy) == $'omarchy-shell shell rescanPlugins\nomarchy-plugin-enable toorop.thula\nomarchy-dictation-use thula\nomarchy-restart-hyprctl ' ]]
  [[ -x /usr/bin/omarchy-dictation-thula ]]
  echo "ok: the wave is in the bar of Omarchy"
  # An older wave is replaced, and the choices of the user stay.
  echo old > ~/.config/omarchy/plugins/toorop.thula/Service.qml
  echo another > ~/.config/omarchy/defaults/dictation
fi

# The same version once more is a new file too: the program in memory leaves its place to it.
put
wait_for "the new version takes over" other $old
wait_for "it answers" in_memory
if [[ $package != *.deb ]]; then
  wait_for "the new wave takes over" diff -r /usr/share/thula/omarchy ~/.config/omarchy/plugins/toorop.thula
  [[ $(cat ~/.config/omarchy/defaults/dictation) == another && $(grep -c enable /tmp/omarchy) == 1 ]]
  echo "ok: the choices of the user stay"
fi
if running | grep "/proc/$old/"; then echo "FAILED: the old one is still there" >&2; exit 1; fi

take_away
wait_for "it stops once it is removed" gone
[[ ! -e /usr/lib/thula && ! -e /usr/share/thula && ! -e /usr/share/gnome-shell/extensions/thula@dppst.com ]]
echo "ok: nothing is left"
