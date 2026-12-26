#!/bin/bash
# Installs Galdr for the current user. Run it again after changing plugin/.
# The commands are links to this folder, so changes to bin/ apply at once. The plugin
# is copied: the bar only watches real folders, a linked one would keep its old code.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
plugin=~/.config/omarchy/plugins/toorop.galdr
state="${XDG_STATE_HOME:-$HOME/.local/state}/galdr/state"

for tool in pw-record ffmpeg curl jq wl-copy omarchy-dictation; do
  command -v "$tool" >/dev/null || { echo "Missing: $tool" >&2; exit 1; }
done

mkdir -p ~/.local/bin ~/.config/omarchy/plugins "${state%/*}"
[[ -s $state ]] || echo idle > "$state"
ln -sfn "$here/bin/galdr" ~/.local/bin/galdr
ln -sfn "$here/bin/omarchy-dictation-galdr" ~/.local/bin/omarchy-dictation-galdr

omarchy plugin validate "$here/plugin"
[[ -L $plugin ]] && rm "$plugin"
mkdir -p "$plugin"
cp -r "$here/plugin/." "$plugin/"
omarchy-shell shell rescanPlugins >/dev/null
omarchy bar put toorop.galdr --before toorop.dictation-mute || omarchy bar put toorop.galdr --section right
echo "Done. Click the new icon in the bar to dictate with Galdr."
