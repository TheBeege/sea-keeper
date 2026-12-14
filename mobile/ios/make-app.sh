#!/usr/bin/env bash
# Build "Sea Keeper.app" for an iPhone/iPad or for the iOS Simulator.
# Usage: mobile/ios/make-app.sh <device|simulator> <out dir>
# Run from the repository root on macOS with Xcode. Writes <out dir>/Sea Keeper.app, and for
# a device build also <out dir>/sea-keeper-unsigned.ipa.
#
# The device build is NOT signed: it can't be installed on a phone as it is. Signing needs an
# Apple Developer account (see mobile/README.md). The simulator build is signed ad hoc, which
# is all the Simulator asks for.
set -euo pipefail
kind=$1 out=$2
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
build=${SEA_KEEPER_BUILD_NUMBER:-1}
bundle_id=${SEA_KEEPER_BUNDLE_ID:-com.thebeege.seakeeper}

case $kind in
  device) target=aarch64-apple-ios platform=iPhoneOS sdk=iphoneos ;;
  simulator) target=aarch64-apple-ios-sim platform=iPhoneSimulator sdk=iphonesimulator ;;
  *) echo "usage: $0 <device|simulator> <out dir>" >&2; exit 2 ;;
esac

# Phones update through the App Store, so no built-in updater.
export IPHONEOS_DEPLOYMENT_TARGET=15.0
cargo build --release --locked --target "$target" -p sea-keeper --bin sea-keeper --no-default-features

mkdir -p "$out"
app="$out/Sea Keeper.app"
rm -rf "$app"
mkdir -p "$app"
cp "target/$target/release/sea-keeper" "$app/sea-keeper"
sed -e "s/@VERSION@/$version/g" -e "s/@BUILD@/$build/g" -e "s/@BUNDLE_ID@/$bundle_id/g" \
    -e "s/@PLATFORM@/$platform/g" -e "s/@PLATFORM_LOWER@/$sdk/g" \
    mobile/ios/Info.plist > "$app/Info.plist"
# The game finds assets/ next to its executable (sim_plugin::assets_dir).
cp -R assets "$app/assets"

# The app icon: one 1024 px image, compiled into Assets.car by actool.
icons=$(mktemp -d)
set_dir="$icons/Assets.xcassets/AppIcon.appiconset"
mkdir -p "$set_dir"
cp packaging/icons/sea-keeper-ios.png "$set_dir/icon.png"
cat > "$icons/Assets.xcassets/Contents.json" <<'JSON'
{ "info": { "author": "xcode", "version": 1 } }
JSON
cat > "$set_dir/Contents.json" <<'JSON'
{
  "images": [{ "filename": "icon.png", "idiom": "universal", "platform": "ios", "size": "1024x1024" }],
  "info": { "author": "xcode", "version": 1 }
}
JSON
xcrun actool "$icons/Assets.xcassets" --compile "$app" --platform "$sdk" \
  --minimum-deployment-target 15.0 --app-icon AppIcon --target-device iphone --target-device ipad \
  --output-partial-info-plist "$icons/partial.plist" > /dev/null
# Merge CFBundleIcons from actool into the app's Info.plist.
/usr/libexec/PlistBuddy -x -c "Merge $icons/partial.plist" "$app/Info.plist" > /dev/null
plutil -lint "$app/Info.plist"
rm -rf "$icons"

if [ "$kind" = simulator ]; then
  codesign --force --sign - --timestamp=none "$app"
else
  rm -rf "$out/Payload" "$out/sea-keeper-unsigned.ipa"
  mkdir -p "$out/Payload"
  cp -R "$app" "$out/Payload/"
  (cd "$out" && zip -qr sea-keeper-unsigned.ipa Payload)
  rm -rf "$out/Payload"
fi
echo "Built $app ($kind, $version build $build)"
