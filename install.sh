#!/bin/bash
# Installs Thula for the current user, on Omarchy. Run it again for each new version:
# the previous one is kept in ~/.local/state/thula/previous.
# Everything is copied: working in this folder changes nothing to the one in use.
set -euo pipefail
cd "$(dirname "$0")"
bin=~/.local/bin
share="${XDG_DATA_HOME:-$HOME/.local/share}"
state="${XDG_STATE_HOME:-$HOME/.local/state}/thula"
config="${XDG_CONFIG_HOME:-$HOME/.config}/omarchy"
plugin="$config/plugins/toorop.thula"

for tool in cargo pw-record omarchy-dictation; do
  command -v "$tool" >/dev/null || { echo "Missing: $tool" >&2; exit 1; }
done
cargo build --release
omarchy plugin validate plugin

# A key pressed meanwhile must always find a whole program: it is put in place at once.
put() { install -Dm "$1" "$2" "$3.new" && mv "$3.new" "$3"; }
mkdir -p "$state"
if [[ -e $bin/thula ]]; then cp "$bin/thula" "$state/previous"; fi
put 755 target/release/thula "$bin/thula"
put 755 packaging/linux/omarchy-dictation-thula "$bin/omarchy-dictation-thula"
put 644 crates/thula-window/icons/app.svg "$share/icons/hicolor/scalable/apps/thula.svg"
put 644 packaging/linux/thula.desktop "$share/applications/thula.desktop"

# The wave. A copy, because the bar only watches real folders.
if ! diff -rq plugin "$plugin" >/dev/null 2>&1; then
  rm -rf "$plugin"
  mkdir -p "${plugin%/*}"
  cp -r plugin "$plugin"
  omarchy-shell shell rescanPlugins >/dev/null
  omarchy plugin enable toorop.thula
fi

# The dictation keys of Omarchy run the program named here.
mkdir -p "$config/defaults"
echo thula > "$config/defaults/dictation"

# The old version leaves once the dictation in progress is over, and the new one waits
# for its model to be unloaded.
until "$bin/thula" quit 2>/dev/null; do sleep 0.5; done
mkdir -p "$XDG_RUNTIME_DIR/thula"
flock -w 10 "$XDG_RUNTIME_DIR/thula/lock" true
# Started by Hyprland, not by this terminal, which may be closed.
hyprctl dispatch "hl.dsp.exec_cmd(\"$bin/thula daemon\")" >/dev/null
echo "Thula is installed. If its window is open, close it and open it again."
