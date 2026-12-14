#!/usr/bin/env bash
# Build Sea Keeper.app (universal: Apple silicon + Intel) and wrap it in a DMG.
# Usage: packaging/macos/make-dmg.sh <version> <arm64 binary> <x86_64 binary> <out.dmg>
# Run from the repository root on macOS.
#
# Signing (docs/code-signing.md):
#   MACOS_SIGN_IDENTITY  "Developer ID Application: ..." in the keychain. Unset: ad-hoc signing,
#                        which runs but makes Gatekeeper block the first launch.
#   APPLE_API_KEY_PATH, APPLE_API_KEY_ID, APPLE_API_ISSUER_ID
#                        App Store Connect API key. Set with an identity: the DMG is notarized
#                        and the ticket stapled, so Gatekeeper opens it without a warning.
set -euo pipefail
version=$1 arm=$2 x86=$3 out=$4

work=$(mktemp -d)
app="$work/Sea Keeper/Sea Keeper.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

lipo -create -output "$app/Contents/MacOS/sea-keeper" "$arm" "$x86"
chmod 755 "$app/Contents/MacOS/sea-keeper"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
cp packaging/icons/sea-keeper.icns "$app/Contents/Resources/sea-keeper.icns"
cp -R assets "$app/Contents/Resources/assets"
# Tells the game's updater it is the app from the disk image (crates/game/src/update).
printf dmg > "$app/Contents/Resources/assets/install-kind"
cp LICENSE README.md CHANGELOG.md "$app/Contents/Resources/"

identity=${MACOS_SIGN_IDENTITY:-}
if [ -n "$identity" ]; then
  # Hardened runtime and a secure timestamp are what notarization asks for. The app has one
  # executable and no frameworks, so signing the bundle covers everything.
  codesign --force --options runtime --timestamp --sign "$identity" "$app"
else
  # Apple silicon refuses to run unsigned code, so sign ad hoc (no identity needed).
  codesign --force --deep --sign - "$app"
fi
codesign --verify --deep --strict --verbose=2 "$app"

ln -s /Applications "$work/Sea Keeper/Applications"
hdiutil create -volname "Sea Keeper $version" -srcfolder "$work/Sea Keeper" -fs HFS+ \
  -format UDZO -imagekey zlib-level=9 -ov "$out"
hdiutil verify "$out"
rm -rf "$work"

if [ -n "$identity" ]; then
  codesign --force --timestamp --sign "$identity" "$out"
  codesign --verify --verbose=2 "$out"
fi

if [ -n "$identity" ] && [ -n "${APPLE_API_KEY_PATH:-}" ]; then
  # Apple checks the disk image and the app inside it; usually a few minutes.
  result=$(xcrun notarytool submit "$out" --key "$APPLE_API_KEY_PATH" \
    --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID" \
    --wait --timeout 2h --output-format json)
  echo "$result"
  id=$(echo "$result" | sed -n 's/.*"id" *: *"\([^"]*\)".*/\1/p' | head -1)
  status=$(echo "$result" | sed -n 's/.*"status" *: *"\([^"]*\)".*/\1/p' | head -1)
  if [ "$status" != "Accepted" ]; then
    echo "Notarization failed: ${status:-no status}" >&2
    if [ -n "$id" ]; then
      xcrun notarytool log "$id" --key "$APPLE_API_KEY_PATH" \
        --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER_ID" >&2 || true
    fi
    exit 1
  fi
  # Staple the ticket so the first launch works offline too.
  xcrun stapler staple "$out"
  xcrun stapler validate "$out"
  spctl --assess --type open --context context:primary-signature --verbose=2 "$out"
fi
