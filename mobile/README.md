# Sea Keeper on phones and tablets

The game runs on Android 12+ and iOS/iPadOS 15+, in landscape. The same Rust code runs
everywhere; this folder holds the small native shells.

- `android/`: a GameActivity app (Gradle). CI builds the Rust library with `cargo ndk`, then
  the APK and the Play App Bundle. See `.github/workflows/android.yml`. Each GitHub release
  also gets a release APK to install by hand, `sea-keeper-<version>-android.apk` (the `apk`
  job in `.github/workflows/release.yml`).
- `ios/`: `Info.plist` and `make-app.sh`, which builds `Sea Keeper.app` with plain `cargo`
  (no Xcode project). See `.github/workflows/ios.yml`.

## Touch controls

Touch acts as the mouse, so every menu and panel works by touch (`crates/game/src/touch.rs`).

| Gesture | Does |
| --- | --- |
| Tap a button or the sea | Click (select a zone, cast the power being aimed) |
| Drag a panel up or down | Scroll it |
| One finger on the sea | Pan the camera |
| Pinch | Zoom |
| Twist two fingers | Turn the camera |
| Slide two fingers up or down | Tilt the camera |
| Android back button | Esc (close a panel, open the menu) |

Try it on a desktop touch screen with `SEA_KEEPER_TOUCH=1`.

## What CI checks

- **Android**: builds a debug APK and a release `.aab`, then installs the APK on a Pixel 6
  emulator and plays by touch (`android/ci-playtest.sh`): opens New game, starts a vents world,
  pans, casts Earth-shake. The screenshots are in the `sea-keeper-android-playtest` artifact.
- **iOS**: builds for the Simulator, boots it on an iPhone simulator and takes a screenshot
  (`sea-keeper-ios-simulator` artifact), and builds an unsigned device `.ipa`.

## What needs the owner's accounts

None of these can be done from CI without them.

### The release APK's signing key (free, no account)

Android only installs an update over an app signed with the same key. Until the key below
exists, each release's APK is signed with a one-off key made in CI, so players must uninstall
the old version (losing its worlds) before installing a new one. To fix that, do steps 2 and 3
of the Google Play list below: the same upload key then signs every release APK and the Play
bundle. Never lose or change it: APKs signed with a new key can't update old installs.
Apps installed from Google Play are signed by Google instead, so a phone can't switch between
a Play install and a GitHub APK without uninstalling.

### Google Play (one-time $25)

1. Create a Google Play developer account at <https://play.google.com/console/signup>.
   New personal accounts must run a closed test with at least 12 testers for 14 days before
   the app can go to production.
2. Create an upload key on your computer (keep the file and passwords safe):
   `keytool -genkeypair -v -keystore upload.jks -alias upload -keyalg RSA -keysize 2048 -validity 10000`
3. Add these repository secrets (Settings > Secrets and variables > Actions):
   `ANDROID_UPLOAD_KEYSTORE_BASE64` (`base64 -w0 upload.jks`), `ANDROID_UPLOAD_STORE_PASSWORD`,
   `ANDROID_UPLOAD_KEY_ALIAS` (`upload`), `ANDROID_UPLOAD_KEY_PASSWORD`.
   The next Android workflow run then signs `sea-keeper-android-bundle`, and the next
   release signs its APK.
4. In Play Console create the app (package `com.thebeege.seakeeper`), turn on Play App
   Signing, and upload the `.aab` to internal testing. Store listing needs a 512 px icon
   (`packaging/icons/sea-keeper.png`), a 1024x500 feature graphic and phone screenshots.
5. Bump `versionCode` in `android/app/build.gradle` for every upload and every release.

### Apple App Store ($99 a year)

1. Join the Apple Developer Program at <https://developer.apple.com/programs/enroll/>.
2. Register the bundle id `com.thebeege.seakeeper` and create the app in App Store Connect.
3. For CI signing, add secrets: an Apple Distribution certificate (`.p12`, base64) and its
   password, an App Store provisioning profile (base64), and an App Store Connect API key
   (key id, issuer id, `.p8`) for uploads to TestFlight. Signing and upload steps are not in
   the workflow yet; they get added once these exist.
4. Without a paid account, the unsigned `.ipa` can still be sideloaded for testing with a free
   Apple ID through Xcode or a tool like Sideloadly (the install expires after 7 days).

## Known gaps

- Phones (about 850x390 logical px) use the desktop HUD at a smaller scale. It works, but the
  panels crowd the sea; a compact phone layout is the next step. Tablets fit well.
- Typing a world name needs the on-screen keyboard, which isn't wired up yet. Leaving the
  name empty lets the sea name itself.
- Photo mode's free camera has no touch controls yet.
- Not yet tried on a real phone or tablet: only the Android emulator and the iOS Simulator.
