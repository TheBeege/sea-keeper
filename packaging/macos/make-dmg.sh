#!/usr/bin/env bash
# Build Poseidon.app (universal: Apple silicon + Intel) and wrap it in a DMG.
# Usage: packaging/macos/make-dmg.sh <version> <arm64 binary> <x86_64 binary> <out.dmg>
# Run from the repository root on macOS. The app is ad-hoc signed only (see the README).
set -euo pipefail
version=$1 arm=$2 x86=$3 out=$4

work=$(mktemp -d)
app="$work/Poseidon/Poseidon.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

lipo -create -output "$app/Contents/MacOS/poseidon" "$arm" "$x86"
chmod 755 "$app/Contents/MacOS/poseidon"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
cp packaging/icons/poseidon.icns "$app/Contents/Resources/poseidon.icns"
cp -R assets "$app/Contents/Resources/assets"
cp LICENSE README.md CHANGELOG.md "$app/Contents/Resources/"

# Apple silicon refuses to run unsigned code, so sign ad hoc (no identity needed).
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

ln -s /Applications "$work/Poseidon/Applications"
hdiutil create -volname "Poseidon $version" -srcfolder "$work/Poseidon" -fs HFS+ \
  -format UDZO -imagekey zlib-level=9 -ov "$out"
hdiutil verify "$out"
rm -rf "$work"
