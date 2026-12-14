#!/usr/bin/env bash
# Install the debug APK on a running emulator and play a little by touch: open New game,
# start a Classic vents world, skip the tips, drag the camera, cast Earth-shake.
# Screenshots go to playtest/ and are also printed as base64 between PNG_BASE64 markers, so
# they can be read from the job log. Tap spots are screen pixels for a Pixel 6 in landscape
# (2400x1080, 420 dpi; the game window starts right of the camera cutout). The emulator draws
# with a software GPU at a few frames a second, hence the long waits.
# Usage: mobile/android/ci-playtest.sh <apk>
set -uo pipefail
apk=$1
pkg=com.thebeege.seakeeper
out=playtest
mkdir -p "$out"

shot() {
  adb exec-out screencap -p > "$out/$1.png"
  echo "PNG_BASE64_BEGIN $1"; base64 -w 0 "$out/$1.png"; echo; echo "PNG_BASE64_END $1"
}
alive() {
  local pid
  pid=$(adb shell pidof $pkg | tr -d '\r')
  echo "After $1: game process ${pid:-GONE}"
  [ -n "$pid" ]
}

# Don't show Android's "Viewing full screen" hint over the game.
adb shell settings put secure immersive_mode_confirmations confirmed
adb install -r "$apk"
adb logcat -c
adb shell am start -W -n $pkg/.MainActivity
sleep 45
shot 1-title
alive "launch" || fail=1

adb shell input tap 1200 650   # New game
sleep 10
shot 2-new-game

adb shell input tap 1378 176   # Classic map size (phones start on Medium)
sleep 6
adb shell input tap 240 660    # Vents card: starts the world
sleep 30
shot 3-in-game
alive "starting a world" || fail=1

adb shell input tap 1157 814   # Skip the tips
sleep 8
shot 4-tips-skipped
adb shell input swipe 1300 300 1700 500 3000   # one-finger drag on the sea: pan
sleep 8
shot 5-panned

adb shell input tap 852 970    # Earth-shake
sleep 6
shot 6-aiming
adb shell input tap 1200 360   # cast it on the sea
sleep 10
shot 7-earth-shake
alive "playing by touch" || fail=1

adb logcat -d > "$out/logcat.txt"
grep -E "RustStdoutStderr|sea_keeper|AndroidRuntime|panicked|FATAL|ANR" "$out/logcat.txt" | tail -200
exit ${fail:-0}
