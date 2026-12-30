#!/bin/bash
# Makes Thula.app and Thula.dmg, on a Mac, in target/macos.
#
#   packaging/macos/build.sh [x86_64|aarch64]     the processor of this Mac without a name
#
# THULA_SIGN is the name of a certificate of the keychain. macOS remembers the permissions of
# the user by the signature: without a certificate, it asks for them again after each build.
set -euo pipefail
cd "$(dirname "$0")/../.."
arch="${1:-$(uname -m)}"
arch="${arch/arm64/aarch64}"
target="$arch-apple-darwin"
out="target/macos"
app="$out/Thula.app"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

export MACOSX_DEPLOYMENT_TARGET=12.0
if [[ $arch == x86_64 ]]; then
  # The engine leaves these out for the Macs of before 2013. They cannot have macOS 12, except
  # the Mac Pro of 2013, and the local models are several times slower without them.
  export TRANSCRIBE_CMAKE_ARGS="-DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_BMI2=ON"
fi
cargo build --release --target "$target" -p thula

# See crates/thula/build.rs.
if nm -m "target/$target/release/thula" | grep AudioHardwareCreateProcessTap | grep -v weak; then
  echo "This program would not start before macOS 14.2" >&2
  exit 1
fi

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "target/$target/release/thula" "$app/Contents/MacOS/Thula"
cp packaging/macos/Thula.icns "$app/Contents/Resources/"
packaging/licences.sh "$target" > "$app/Contents/Resources/Licences.txt"
sed "s/@VERSION@/$version/; s/@MINIMUM@/$MACOSX_DEPLOYMENT_TARGET/" packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign "${THULA_SIGN:--}" "$app"
codesign --verify --strict "$app"

# To install: Thula is dragged onto the folder next to it.
disk="$out/disk"
rm -rf "$disk"
mkdir -p "$disk"
cp -R "$app" "$disk/"
ln -s /Applications "$disk/Applications"
hdiutil create -quiet -volname Thula -srcfolder "$disk" -ov -format UDZO "$out/Thula-$arch.dmg"
rm -rf "$disk"
ls -l "$out"
