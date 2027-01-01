#!/bin/bash
# Publishes the version of Cargo.toml for the three systems at once, in two steps.
#
#   packaging/release.sh draft     gathers the files, checks them, and makes a draft on GitHub,
#                                  which only the maintainer sees. Can be run again
#   packaging/release.sh publish   makes that draft public. Thula then proposes it to everybody
#
# Before the draft, for the commit to publish:
#   - Cargo.toml has the version, and CHANGELOG.md has "## [VERSION] - DATE", with the date of today;
#   - GitHub has made the packages for Linux: git push origin main:linux
#   - GitHub has made and signed the versions for Mac:
#     git push origin main:mac, then gh workflow run mac.yml --ref mac -f sign=true
#   - THULA_WINDOWS is a command that makes Thula-Setup.exe from the folder THULA_PROJET, in the
#     folder THULA_SORTIE. GitHub does not make this one.
#
# After "publish", the site has to be put online: cd site && npm run build && wrangler deploy
set -euo pipefail
cd "$(dirname "$0")/.."
step="${1-}"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
tag="v$version" commit=$(git rev-parse HEAD) repository=toorop/thula
folder="target/release-$version"
# The names never change: the addresses of the site lead to the last version for ever.
files=(Thula-Setup.exe Thula-aarch64.dmg Thula-x86_64.dmg thula_amd64.deb PKGBUILD latest.json latest.json.minisig)
fail() { echo "$*" >&2; exit 1; }
# Where the draft is, and whether it still is one. A draft has no tag yet.
release() { gh api "repos/$repository/releases" --jq ".[] | select(.tag_name == \"$tag\") | $1"; }

draft() {
  [[ -z $(git status --porcelain) ]] || fail "Some changes are not committed"
  [[ ${version%%.*} != 0 || ${version#0.} != 1.* ]] || fail "$version is a number for trials: never publish it"
  git fetch -q origin main
  git merge-base --is-ancestor "$commit" origin/main || fail "This commit is not in main, on GitHub"
  grep -qxF "## [$version] - $(date +%F)" CHANGELOG.md || fail "CHANGELOG.md has no \"## [$version] - $(date +%F)\""
  [[ $(release .draft) != false ]] || fail "$version is already published: take another number"
  : "${THULA_WINDOWS:?the command that makes the installer for Windows}"

  rm -rf "$folder"
  mkdir -p "$folder"
  take linux.yml Thula-linux
  take mac.yml Signed
  # From the commit alone, whatever else is in this folder.
  local code
  code=$(mktemp -d)
  git archive "$commit" | tar -x -C "$code"
  THULA_PROJET="$code" THULA_SORTIE="$PWD/$folder" bash -c "$THULA_WINDOWS"
  rm -rf "$code"

  check
  THULA_VERSION="$version" packaging/latest.sh "$folder"
  notes > "$folder/notes.md"
  # An older draft of this version is replaced as a whole.
  local old
  old=$(release .id)
  [[ -z $old ]] || gh api -X DELETE "repos/$repository/releases/$old"
  (cd "$folder" && gh release create "$tag" -R "$repository" --draft --target "$commit" --title "Thula $version" --notes-file notes.md "${files[@]}")
  compare
  echo "The draft is ready: $(release .html_url)"
  echo "Nobody else sees it. To make it public: packaging/release.sh publish"
}

# What GitHub has made from this very commit, and that has passed its tests.
take() {
  local run
  run=$(gh run list -R "$repository" --workflow "$1" --commit "$commit" --status success --limit 20 --json databaseId --jq '.[].databaseId' |
    while read -r one; do
      gh api "repos/$repository/actions/runs/$one/artifacts" --jq ".artifacts[] | select(.name == \"$2\" and .expired == false) | $one"
    done | head -1)
  [[ -n $run ]] || fail "$1 has no finished run with $2 for this commit"
  gh run download "$run" -R "$repository" -n "$2" -D "$folder"
}

# Each file is there, and is of this version: one left from a trial would go to everybody.
check() {
  local name found
  for name in "${files[@]:0:5}"; do [[ -s $folder/$name ]] || fail "Missing: $name"; done
  found=$(bsdtar -xOf "$folder/thula_amd64.deb" 'control.tar*' | bsdtar -xOf - ./control | sed -n 's/^Version: //p')
  [[ $found == "$version" ]] || fail "thula_amd64.deb is of version $found"
  grep -qx "pkgver=$version" "$folder/PKGBUILD" || fail "PKGBUILD is of another version"
  grep -qF "$(sha256sum "$folder/thula_amd64.deb" | cut -d' ' -f1)" "$folder/PKGBUILD" || fail "PKGBUILD is for another package"
  # Written by the installer in its own description, in the letters of Windows.
  python3 - "$version" "$folder/Thula-Setup.exe" <<'P' || fail "Thula-Setup.exe is of another version"
import sys
version, name = sys.argv[1:]
text = ('ProductVersion\0' ).encode('utf-16-le')
data = open(name, 'rb').read()
at = data.find(text)
sys.exit(at < 0 or version.encode('utf-16-le') not in data[at:at + 80])
P
}

notes() {
  cat <<N
| System | File |
|---|---|
| **Windows** | \`Thula-Setup.exe\` |
| **Mac with an Apple chip** (M1 and later) | \`Thula-aarch64.dmg\` |
| **Mac with an Intel processor** | \`Thula-x86_64.dmg\` |
| **Ubuntu 26.04, Debian 13**, with GNOME | \`thula_amd64.deb\` |
| **Arch Linux**, with GNOME | \`PKGBUILD\` |
| **Omarchy** | [Built from the code](https://thula.dppst.com/docs/install-linux/) |

[How to install it](https://thula.dppst.com/docs/#where-it-works)

N
  # What the changelog says of this version, without its title.
  awk -v start="## [$version]" 'index($0, "## [") == 1 { on = index($0, start) == 1; next } on' CHANGELOG.md
}

# What is on GitHub is what was signed here.
compare() {
  local name mine theirs
  for name in "${files[@]}"; do
    mine="sha256:$(sha256sum "$folder/$name" | cut -d' ' -f1)"
    theirs=$(release ".assets[] | select(.name == \"$name\") | .digest")
    [[ $mine == "$theirs" ]] || fail "$name on GitHub is not the one of $folder"
  done
}

publish() {
  [[ $(release .draft) == true ]] || fail "There is no draft of $version: packaging/release.sh draft"
  [[ $(release .target_commitish) == "$commit" ]] || fail "The draft is of another commit"
  compare
  gh release edit "$tag" -R "$repository" --draft=false --latest
  # As everybody now gets it.
  local name address="https://github.com/$repository/releases/latest/download"
  for name in "${files[@]}"; do
    curl -sfL --retry 5 --retry-all-errors "$address/$name" | cmp - "$folder/$name" || fail "$address/$name is not the right file"
  done
  echo "Thula $version is public. The site now: cd site && npm run build && wrangler deploy"
}

case $step in
  draft | publish) "$step" ;;
  *) sed -n '2,/^set/p' "$0" | sed '$d; s/^# \{0,1\}//' >&2; exit 1 ;;
esac
