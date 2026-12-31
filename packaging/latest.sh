#!/bin/bash
# Writes the file by which Thula knows that a new version is out, and signs it:
#
#   packaging/latest.sh FOLDER
#
# FOLDER holds the installers of the version of Cargo.toml, or of THULA_VERSION. Those that are
# there are listed; `latest.json` and `latest.json.minisig` are put next to them. All of them
# then go to the same release of GitHub, which must not be marked as a "pre-release": GitHub
# does not count those as the latest.
#
# The key stays on the computer of the maintainer, and never goes to GitHub. The other half is
# in crates/thula-core/src/updates.rs. Without it, no new version reaches those who have Thula.
set -euo pipefail
cd "$(dirname "$0")/.."
folder="${1:?the folder of the installers}"
key="${THULA_KEY:-$HOME/.minisign/thula.key}"
version="${THULA_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)}"
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "$version is not a version" >&2; exit 1; }

files=""
for one in windows-x86_64:Thula-Setup.exe macos-aarch64:Thula-aarch64.dmg macos-x86_64:Thula-x86_64.dmg; do
  system="${one%%:*}" name="${one#*:}"
  [[ -f $folder/$name ]] || { echo "Not there, left out: $name" >&2; continue; }
  sha256=$(sha256sum "$folder/$name" | cut -d' ' -f1)
  files+="${files:+,}\"$system\":{\"filename\":\"$name\",\"size\":$(stat -c %s "$folder/$name"),\"sha256\":\"$sha256\"}"
done
[[ -n $files ]] || { echo "Nothing to publish in $folder" >&2; exit 1; }

printf '{"version":"%s","files":{%s}}\n' "$version" "$files" > "$folder/latest.json"
minisign -S -s "$key" -m "$folder/latest.json" -t "Thula $version" >/dev/null
# With the half that Thula has: the wrong key would be found out too late.
public=$(sed -n 's/^const KEY: &str = "\(.*\)";/\1/p' crates/thula-core/src/updates.rs)
minisign -V -P "$public" -m "$folder/latest.json"
