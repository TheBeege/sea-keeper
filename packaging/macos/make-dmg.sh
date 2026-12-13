#!/usr/bin/env bash
# Build Sea Keeper.app (universal: Apple silicon + Intel) and wrap it in a DMG.
# Usage: packaging/macos/make-dmg.sh <version> <arm64 binary> <x86_64 binary> <out.dmg>
# Run from the repository root on macOS. The app is ad-hoc signed only (see the README).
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

# Apple silicon refuses to run unsigned code, so sign ad hoc (no identity needed).
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

ln -s /Applications "$work/Sea Keeper/Applications"
hdiutil create -volname "Sea Keeper $version" -srcfolder "$work/Sea Keeper" -fs HFS+ \
  -format UDZO -imagekey zlib-level=9 -ov "$out"
hdiutil verify "$out"
rm -rf "$work"
