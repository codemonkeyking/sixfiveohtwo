#!/bin/bash
# Builds target/dmg/six-<version>-arm64.dmg with six.app in it (ADR 0150).
# `make dmg` calls it.
#
#   SIX_SIGN_ID         an identity in the keychain, "Developer ID Application:
#                       ..."; without it the app is signed ad hoc
#   SIX_NOTARY_PROFILE  a profile that `xcrun notarytool store-credentials` has
#                       saved in the keychain; then the image is notarized
set -euo pipefail

fail() {
  echo "make dmg $1" >&2
  exit 1
}

id="${SIX_SIGN_ID:--}"
profile="${SIX_NOTARY_PROFILE:-}"
case "$(uname -sm)" in
  "Darwin arm64") ;;
  *) fail "needs macOS on Apple silicon" ;;
esac
if [ -n "$profile" ] && [ "$id" = "-" ]; then
  fail "needs a Developer ID in SIX_SIGN_ID to notarize with SIX_NOTARY_PROFILE"
fi

cd "$(dirname "$0")/.."
cargo="${CARGO:-cargo}"
out="$PWD/target/dmg"
mkdir -p "$out"
version="$("$cargo" pkgid --package six)"
version="${version##*[#@]}"
image="$out/six-$version-arm64.dmg"
# An older image must not pass for this one if a step fails, so nothing has the
# final name before all steps are done.
rm -f "$image"
work="$(mktemp -d "$out/build.XXXXXX")"
trap 'rm -rf "$work"' EXIT

echo "building six and its examples"
"$cargo" run --quiet --locked --release --package six-bundle -- "$work"
# Panics name source files; without this they would tell the builder's home.
# The flags need a build of their own, which later runs reuse.
sep=$'\x1f'
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/home${sep}--remap-path-prefix=$PWD=/six" \
  MACOSX_DEPLOYMENT_TARGET=11.0 CARGO_TARGET_DIR="$out/cargo" \
  "$cargo" build --quiet --locked --release --package six

app="$work/six.app"
mkdir -p "$app/Contents/MacOS"
cp "$out/cargo/release/six" "$app/Contents/MacOS/six"
if grep -rqF "$HOME" "$app"; then
  fail "found the path of your home directory in the app"
fi
iconutil --convert icns --output "$app/Contents/Resources/six.icns" "$work/six.iconset"

echo "signing"
if [ "$id" = "-" ]; then
  codesign --force --sign - "$app"
else
  codesign --force --options runtime --timestamp --sign "$id" "$app"
fi
codesign --verify --deep --strict "$app"

echo "writing the disk image"
mkdir "$work/image"
mv "$app" "$work/image/"
ln -s /Applications "$work/image/Applications"
hdiutil create -quiet -fs HFS+ -format UDZO -volname six -srcfolder "$work/image" "$work/six.dmg"
if [ "$id" != "-" ]; then
  codesign --timestamp --sign "$id" "$work/six.dmg"
fi
if [ -n "$profile" ]; then
  echo "notarizing"
  xcrun notarytool submit --wait --keychain-profile "$profile" "$work/six.dmg"
  xcrun stapler staple "$work/six.dmg"
fi
mv "$work/six.dmg" "$image"
echo "${image#"$PWD"/}"
if [ -z "$profile" ]; then
  echo "It is not notarized: macOS blocks a downloaded copy until its user allows it"
  echo "in System Settings > Privacy & Security."
fi
