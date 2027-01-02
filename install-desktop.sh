#!/usr/bin/env bash
# Install the Llama Control desktop launcher with this checkout's real path.
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$DIR/llama-control.desktop"
TMP="$(mktemp)"
trap 'rm -f "$TMP"' EXIT

sed "s|/path/to/llama.cpp-tuned|$DIR|g" "$SRC" > "$TMP"
install -Dm644 "$TMP" "$HOME/.local/share/applications/llama-control.desktop"
rm -f "$HOME/.local/share/applications/llama-muse.desktop"
DESKTOP="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
if [ -n "$DESKTOP" ] && [ -d "$DESKTOP" ]; then
  install -m644 "$TMP" "$DESKTOP/llama-control.desktop"
  rm -f "$DESKTOP/llama-muse.desktop"
fi
if command -v kbuildsycoca6 >/dev/null 2>&1; then
  kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
elif command -v kbuildsycoca5 >/dev/null 2>&1; then
  kbuildsycoca5 --noincremental >/dev/null 2>&1 || true
fi
echo "Installed desktop entry with path: $DIR"
