#!/usr/bin/env bash
# Stop the tuned llama.cpp server started from this folder.
set -uo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOG_DIR="$DIR/logs"
ICON="$DIR/assets/llama-muse.svg"
stopped=0

if [ -f "$LOG_DIR/server.pid" ]; then
  pid="$(cat "$LOG_DIR/server.pid" 2>/dev/null || true)"
  if [ -n "${pid:-}" ] && kill -0 "$pid" 2>/dev/null; then
    kill "$pid" 2>/dev/null && stopped=1
  fi
  rm -f "$LOG_DIR/server.pid"
fi

if pkill -f "$DIR/bin/llama-server" 2>/dev/null; then
  stopped=1
fi

if [ "$stopped" = 1 ]; then
  command -v notify-send >/dev/null 2>&1 && notify-send -a "llama.cpp" -i "$ICON" -t 2500 "llama.cpp" "หยุด server แล้ว" >/dev/null 2>&1 || true
else
  command -v notify-send >/dev/null 2>&1 && notify-send -a "llama.cpp" -i "$ICON" -t 2500 "llama.cpp" "server ไม่ได้รันอยู่" >/dev/null 2>&1 || true
fi
