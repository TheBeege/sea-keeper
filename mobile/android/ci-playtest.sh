#!/usr/bin/env bash
# Install the debug APK on a running emulator and play a little by touch: open New game,
# start a Classic vents world, skip the tips, drag the camera, pinch-free power cast.
# Screenshots go to playtest/ and are also printed as base64 between PNG_BASE64 markers, so
# they can be read from the job log. Tap spots are for a Pixel 6 in landscape (2400x1080,
# 420 dpi); see the Android workflow.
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
sleep 4
shot 2-new-game

adb shell input tap 1378 176   # Classic map size (phones start on Medium)
sleep 2
adb shell input tap 240 660    # Vents card: starts the world
sleep 25
shot 3-in-game
alive "starting a world" || fail=1

adb shell input tap 1092 812   # Skip the tips
sleep 2
adb shell input swipe 1300 250 1700 450 700   # one-finger drag on the sea: pan
sleep 2
shot 4-panned

adb shell input tap 790 970    # Earth-shake
sleep 1
adb shell input tap 1250 260   # aim it at the sea
sleep 4
shot 5-earth-shake
alive "playing by touch" || fail=1

adb logcat -d > "$out/logcat.txt"
grep -E "RustStdoutStderr|sea_keeper|AndroidRuntime|panicked|FATAL|ANR" "$out/logcat.txt" | tail -200
exit ${fail:-0}
