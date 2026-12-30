#!/bin/bash
# Writes the licences of all that Thula contains, for the installers.
#
#   packaging/licences.sh TARGET > Licences.txt     such as aarch64-apple-darwin
#
# packaging/licences/ holds the texts that some libraries leave out of their package.
set -euo pipefail
cd "$(dirname "$0")/.."
title() { printf '\n\n================ %s\n\n' "$1"; }

echo "Thula is free software, under the GNU General Public License, version 3: see the end of this file."
echo "Its code: https://github.com/toorop/thula"
echo "It contains the work of others. Their licences:"
title "Catalog of models, from Handy"; cat crates/thula-core/catalog/LICENSE
title "Archivo, the font"; cat crates/thula-window/fonts/OFL.txt
registry=$(echo "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/)
cargo tree --target "$1" -p thula -e normal --prefix none --format '{p}' |
  awk '{print $1, substr($2, 2)}' | sort -u | while read -r name version; do
    case $name in thula | thula-core | thula-window) continue ;; esac
    title "$name $version"
    case $name in
      iced*) cat packaging/licences/iced ;;
      clipboard-win) cat packaging/licences/clipboard-win ;;
      dasp*) cat packaging/licences/dasp ;;
      dispatch) cat packaging/licences/dispatch ;;
      objc* | block2 | dispatch2) cat packaging/licences/objc2 ;;
    esac
    folder="$registry$name-$version"
    [[ -d $folder ]] || continue # iced_winit, in vendor/
    find "$folder" -maxdepth 4 -type f | { grep -iE '/(licen[sc]e|copying|notice|unlicense|third-party)[^/]*$' || true; } |
      grep -v '/bindings/' | sort | while read -r file; do cat "$file"; echo; done || true
  done
title "Thula"; cat LICENSE
