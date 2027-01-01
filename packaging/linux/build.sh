#!/bin/bash
# Makes the package for Debian and Ubuntu, and the PKGBUILD that installs the same program on Arch
# Linux, in target/deb:
#
#   packaging/linux/build.sh
#
# On Debian 13, or in a container of it, as GitHub does (.github/workflows/linux.yml): a program
# runs on the system it was built on and on the newer ones, not on the older ones. Rust comes from
# rustup, the one of Debian is too old. The rest:
#
#   apt install g++ cmake make pkg-config glslc libvulkan-dev spirv-headers dpkg-dev lintian \
#     desktop-file-utils appstream
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
arch=$(dpkg --print-architecture)
target="$(rustc -vV | sed -n 's/^host: //p')"
built="${CARGO_TARGET_DIR:-target}"
out="target/deb"
root="$out/root"
lib="$root/usr/lib/thula"
doc="$root/usr/share/doc/thula"

# The folder of this computer stays out of the messages of errors.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=~ --remap-path-prefix=$PWD=thula"
export CFLAGS="${CFLAGS:-} -ffile-prefix-map=$HOME=~" CXXFLAGS="${CXXFLAGS:-} -ffile-prefix-map=$HOME=~"
messages=$(cargo build --release --locked -p thula --features portable --message-format=json-render-diagnostics)
engine=$(grep -F '"reason":"build-script-executed"' <<< "$messages" | grep -F 'transcribe-cpp-sys' |
  sed -n 's/.*"out_dir":"\([^"]*\)".*/\1/p')
[[ -d $engine/lib ]] || { echo "Where is the engine? $engine" >&2; exit 1; }

rm -rf "$out"
umask 022
mkdir -p "$lib" "$doc"
put() { install -D -m "$1" "$2" "$root/$3"; }
put 755 "$built/release/thula" usr/bin/thula
# The program finds them by crates/thula/build.rs, and the engine takes the one for the processor.
cp -P "$engine"/lib/lib*.so* "$lib/"
strip --strip-unneeded "$root/usr/bin/thula" $(find "$lib" -type f)
# GNOME knows an application by the name of this file: see crates/thula/src/linux/portal.rs.
put 644 packaging/linux/thula.desktop usr/share/applications/com.dppst.thula.desktop
put 644 packaging/linux/com.dppst.thula.metainfo.xml usr/share/metainfo/com.dppst.thula.metainfo.xml
put 644 crates/thula-window/icons/app.svg usr/share/icons/hicolor/scalable/apps/thula.svg
# Thula puts the wave in the bar of Omarchy by itself: crates/thula/src/linux/omarchy.rs.
put 755 packaging/linux/omarchy-dictation-thula usr/bin/omarchy-dictation-thula
for file in plugin/*; do put 644 "$file" "usr/share/thula/omarchy/${file##*/}"; done
for file in extension/*; do put 644 "$file" "usr/share/gnome-shell/extensions/thula@dppst.com/${file##*/}"; done
packaging/licences.sh "$target" > "$doc/copyright"
date=$(date -R -d "@${SOURCE_DATE_EPOCH:-$(date +%s)}")
printf 'thula (%s) stable; urgency=medium\n\n  * See https://thula.dppst.com/docs/changelog/\n\n -- Thula <contact@dppst.com>  %s\n' \
  "$version" "$date" | gzip -9n > "$doc/changelog.gz"

# The libraries it needs, with their versions. The driver of the graphics card is optional.
work="$out/work"
mkdir -p "$work/debian" "$root/DEBIAN"
printf 'Source: thula\n\nPackage: thula\nArchitecture: any\n' > "$work/debian/control"
here="$PWD"
needs=$(
  cd "$work"
  needed=("-e$here/$root/usr/bin/thula") optional=()
  for file in $(find "$here/$lib" -type f); do
    case $file in *vulkan*) optional+=("-e$file") ;; *) needed+=("-e$file") ;; esac
  done
  dpkg-shlibdeps -O --ignore-missing-info "-l$here/$lib" "${needed[@]}" -dRecommends "${optional[@]}"
)
depends=$(sed -n 's/^shlibs:Depends=//p' <<< "$needs")
recommends=$(sed -n 's/^shlibs:Recommends=//p' <<< "$needs")
cat > "$root/DEBIAN/control" <<CONTROL
Package: thula
Version: $version
Architecture: $arch
Maintainer: Thula <contact@dppst.com>
Installed-Size: $(du -k -s --apparent-size "$root/usr" | cut -f1)
Depends: $depends, libwayland-client0, libxkbcommon0, pipewire-bin
Recommends: $recommends, mesa-vulkan-drivers | vulkan-icd, ibus, libglib2.0-bin, wireplumber
Section: utils
Priority: optional
Homepage: https://thula.dppst.com
Description: Voice dictation, with the model of your choice
 Hold a key, talk, let go: the text is written where your cursor is. The model
 runs on your computer, or is an online service with your own key.
 .
 For the GNOME desktop. The extension that comes with it shows a wave while you
 talk: it needs you to log out, then log in, after the installation.
CONTROL
(cd "$root" && find usr -type f -print0 | sort -z | xargs -0 md5sum > DEBIAN/md5sums)
# Without its version: the address of the last one never changes.
package="$out/thula_$arch.deb"
dpkg-deb --root-owner-group --build "$root" "$package" >/dev/null
rm -rf "$work"
sha256=$(sha256sum "$package" | cut -d' ' -f1)
sed -e "s/@VERSION@/$version/" -e "s/@SHA256@/$sha256/" packaging/linux/PKGBUILD.in > "$out/PKGBUILD"

desktop-file-validate "$root/usr/share/applications/"*.desktop
appstreamcli validate --no-net "$root/usr/share/metainfo/"*.xml
# Rules of the archive of Debian, which this package does not go to: no manual page, the engine is
# not a package of its own, and the licences are the whole texts, as in the other installers.
skip=no-manual-page,embedded-library,copyright-file-contains-full-apache-2-license
skip+=,copyright-file-contains-full-gpl-license,copyright-not-using-common-license-for-lgpl,old-fsf-address-in-copyright-file
lintian --allow-root --fail-on error --suppress-tags "$skip" "$package"
dpkg-deb --info "$package"
dpkg-deb --contents "$package"
