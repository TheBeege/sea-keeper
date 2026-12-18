#!/usr/bin/env bash
# Render the game's screens at phone size and fail when any of them don't fit
# (crates/game/src/ui/layout_check.rs explains what counts).
#
#   tools/phone_layout_check.sh [path/to/sea-keeper] [out-dir]
#
# Linux only: runs the game in a virtual X screen (Xvfb) shaped like a Pixel 6 on its side,
# 2400 x 1080 at 2.625x, which the game sees as 914 x 411. Needs xvfb and a Vulkan driver
# (mesa-vulkan-drivers). LANGS (default: all) and the screen lists below can be overridden.
set -u
BIN=${1:-target/debug/sea-keeper}
OUT=${2:-target/phone-layout}
LANGS=${LANGS:-all}
TITLE_SCREENS=${TITLE_SCREENS:-title,new,worlds,challenges,credits,settings-general}
GAME_SCREENS=${GAME_SCREENS:-hud,challenge,zone,species,log,menu,settings-general,settings-display,settings-controls,settings-access,codex,pranks,stats,achievements}
# Screens to check in the first language only (comma list).
FIRST_ONLY=${FIRST_ONLY:-}
WAIT=${WAIT:-8}
# Seconds each run (title, game) may take. The game run checks every language; at 13
# languages a debug build on software Vulkan takes about 30 minutes, so allow an hour.
RUN_TIMEOUT=${RUN_TIMEOUT:-3600}

rm -rf "$OUT"
mkdir -p "$OUT"
HOME_DIR=$(mktemp -d)
DISPLAY_NUM=:${DISPLAY_NUM:-93}
Xvfb "$DISPLAY_NUM" -screen 0 2400x1080x24 >/dev/null 2>&1 &
XVFB=$!
trap 'kill $XVFB 2>/dev/null; rm -rf "$HOME_DIR"' EXIT
sleep 2

run() {
  local name=$1 screens=$2
  shift 2
  echo "::group::$name screens"
  env DISPLAY="$DISPLAY_NUM" WINIT_X11_SCALE_FACTOR=2.625 WAYLAND_DISPLAY= \
    SEA_KEEPER_CONFIG_DIR="$HOME_DIR/config" XDG_DATA_HOME="$HOME_DIR/data" \
    SEA_KEEPER_WINDOW=914x411 SEA_KEEPER_NO_MODS=1 \
    SEA_KEEPER_LAYOUT_CHECK="$OUT/$name" SEA_KEEPER_LAYOUT_SCREENS="$screens" \
    SEA_KEEPER_LAYOUT_LANGS="$LANGS" SEA_KEEPER_LAYOUT_WAIT="$WAIT" \
    SEA_KEEPER_LAYOUT_FIRST_ONLY="$FIRST_ONLY" \
    "$@" timeout "$RUN_TIMEOUT" "$BIN" >"$OUT/$name.log" 2>&1
  local code=$?
  echo "::endgroup::"
  if [ -f "$OUT/$name/report.txt" ]; then
    cat "$OUT/$name/report.txt"
  else
    echo "$name: the check didn't finish (exit $code); last lines of the log:"
    tail -n 30 "$OUT/$name.log"
    code=2
  fi
  return $code
}

status=0
run title "$TITLE_SCREENS" || status=1
# One power used on the starting zone, so the zone card shows its longest lines.
run game "$GAME_SCREENS" env SEA_KEEPER_START=vents SEA_KEEPER_SEASONS=8 SEA_KEEPER_CAST=0,0,0 || status=1
exit $status
