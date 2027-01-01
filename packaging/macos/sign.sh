#!/bin/bash
# Signs a Thula.dmg made by build.sh with the certificate of the maintainer, and has it checked
# by Apple ("notarized"): macOS then opens it without a warning. The file is replaced.
#
#   packaging/macos/sign.sh Thula-x86_64.dmg Thula-aarch64.dmg
#
# Made for GitHub, see .github/workflows/mac.yml. What it needs is in the environment, never in
# the repository:
#   MAC_CERTIFICATE            the "Developer ID Application" certificate and its key: a .p12, in base64
#   MAC_CERTIFICATE_PASSWORD   the password of that file
#   NOTARY_KEY                 the key of App Store Connect, a "team key": the text of the .p8
#   NOTARY_KEY_ID, NOTARY_ISSUER
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${MAC_CERTIFICATE:?}" "${MAC_CERTIFICATE_PASSWORD:?}" "${NOTARY_KEY:?}" "${NOTARY_KEY_ID:?}" "${NOTARY_ISSUER:?}"
umask 077
work="$(mktemp -d)"
keychain="$work/thula.keychain-db"
before=()
while IFS= read -r one; do before+=("$one"); done < <(security list-keychains -d user | sed 's/^ *"//; s/"$//')
clean() {
  hdiutil detach -quiet "$work/in" 2>/dev/null || true
  security list-keychains -d user -s "${before[@]}" || true
  security delete-keychain "$keychain" 2>/dev/null || true
  rm -rf "$work"
}
trap clean EXIT

# A keychain for this only, thrown away at the end.
password="$(uuidgen)"
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 7200 "$keychain"
security unlock-keychain -p "$password" "$keychain"
printf %s "$MAC_CERTIFICATE" | base64 -D > "$work/certificate.p12"
security import "$work/certificate.p12" -k "$keychain" -P "$MAC_CERTIFICATE_PASSWORD" -T /usr/bin/codesign >/dev/null
rm "$work/certificate.p12"
# Without this, macOS asks on the screen whether codesign may use the key.
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain" "${before[@]}"
identity="$(security find-identity -v -p codesigning "$keychain" | awk '/"Developer ID Application: /{print $2; exit}')"
[[ -n $identity ]] || { echo "No valid Developer ID Application certificate" >&2; exit 1; }
printf '%s\n' "$NOTARY_KEY" > "$work/notary.p8"
notary=(--key "$work/notary.p8" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER")

# All of them are sent before the first answer, which may take hours for a certificate that Apple
# has seen little of: on 2026-12-31, the very first one took more than one.
ids=()
for image in "$@"; do
  echo "== $image"
  mkdir -p "$work/in"
  rm -rf "$work/Thula.app"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/in" "$image"
  ditto "$work/in/Thula.app" "$work/Thula.app"
  hdiutil detach -quiet "$work/in"
  codesign --force --options runtime --timestamp --entitlements "$here/Thula.entitlements" \
    --sign "$identity" "$work/Thula.app"
  codesign --verify --strict --verbose=2 "$work/Thula.app"
  "$here/disk.sh" "$work/Thula.app" "$image"
  codesign --timestamp --identifier com.dppst.thula.disk --sign "$identity" "$image"
  xcrun notarytool submit "$image" "${notary[@]}" --output-format json > "$work/answer.json"
  ids+=("$(plutil -extract id raw "$work/answer.json")")
done

for image in "$@"; do
  id="${ids[0]}"
  ids=("${ids[@]:1}")
  echo "== $image, $id"
  # It also fails when it has waited too long, without a word of it: the status tells.
  xcrun notarytool wait "$id" "${notary[@]}" --timeout 4h >/dev/null || true
  xcrun notarytool info "$id" "${notary[@]}" --output-format json > "$work/answer.json"
  status="$(plutil -extract status raw "$work/answer.json")"
  echo "Apple says: $status"
  # Even when it is accepted, there may be warnings.
  xcrun notarytool log "$id" "${notary[@]}" || true
  [[ $status == Accepted ]] || exit 1
  xcrun stapler staple "$image"
  "$here/signed.sh" "$image"
done
