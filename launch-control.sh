#!/usr/bin/env bash
# Desktop launcher for Llama Control (Rust panel): start panel service if needed,
# then open it as a standalone Chrome app window (falls back to default browser).
set -uo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PORT="${LLAMA_PANEL_PORT:-8090}"
URL="http://127.0.0.1:$PORT"
LOG_DIR="$DIR/logs"
ICON="$DIR/assets/icon.png"
mkdir -p "$LOG_DIR"
export MALLOC_ARENA_MAX="${MALLOC_ARENA_MAX:-2}"
export CHROME_DESKTOP="${CHROME_DESKTOP:-llama-control.desktop}"

panel_up() { curl -fsS --max-time 1 "$URL/api/ping" >/dev/null 2>&1; }

if ! panel_up; then
  nohup "$DIR/bin/llama-panel" > "$LOG_DIR/panel.log" 2>&1 &
  echo $! > "$LOG_DIR/panel.pid"
  for i in $(seq 1 60); do
    panel_up && break
    sleep 0.25
  done
fi

if ! panel_up; then
  command -v notify-send >/dev/null 2>&1 && notify-send -u critical -a "llama.cpp" -i "$ICON" "Llama Control" "Failed to start panel. See $LOG_DIR/panel.log" >/dev/null 2>&1 || true
  if command -v kdialog >/dev/null 2>&1; then
    kdialog --title "Llama Control" --sorry "Panel failed to start\nLog: $LOG_DIR/panel.log" >/dev/null 2>&1 || true
  fi
  exit 1
fi

if [ "${LLAMA_NO_OPEN:-0}" = "1" ]; then
  exit 0
fi

CHROME=""
for c in google-chrome-stable google-chrome chromium chromium-browser; do
  if command -v "$c" >/dev/null 2>&1; then CHROME="$c"; break; fi
done

if [ -n "$CHROME" ] && [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
  nohup "$CHROME" --app="$URL" --new-window --window-size=1440,1000 --class=llama-control >/dev/null 2>&1 &
else
  xdg-open "$URL" >/dev/null 2>&1 &
fi
