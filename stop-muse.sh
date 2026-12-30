#!/usr/bin/env bash
# Stop the tuned llama.cpp server started from this folder.
set -uo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOG_DIR="$DIR/logs"
ICON="$DIR/assets/llama-muse.svg"
stopped=0

target="$(readlink -f "$DIR/bin/llama-server" 2>/dev/null || echo "$DIR/bin/llama-server")"
for d in /proc/[0-9]*; do
  pid="${d#/proc/}"
  [ "$pid" = "$$" ] && continue
  exe="$(readlink -f "$d/exe" 2>/dev/null || true)"
  if [ "$exe" = "$target" ]; then
    if kill "$pid" 2>/dev/null; then stopped=1; fi
  fi
done
rm -f "$LOG_DIR/server.pid"

if [ "$stopped" = 1 ]; then
  command -v notify-send >/dev/null 2>&1 && notify-send -a "llama.cpp" -i "$ICON" -t 2500 "llama.cpp" "Server stopped" >/dev/null 2>&1 || true
else
  command -v notify-send >/dev/null 2>&1 && notify-send -a "llama.cpp" -i "$ICON" -t 2500 "llama.cpp" "Server is not running" >/dev/null 2>&1 || true
fi
