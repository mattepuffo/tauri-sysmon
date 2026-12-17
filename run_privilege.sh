#!/usr/bin/env bash

set -e

# Abilita accesso root al display
xhost +si:localuser:root

# Cleanup automatico anche se interrompi con Ctrl+C
cleanup() {
  echo ""
  echo "→ Rimuovo accesso root al display..."
  xhost -si:localuser:root
}
trap cleanup EXIT

echo "→ Avvio Tauri in modalità elevated..."
sudo -E env \
  "PATH=$HOME/.cargo/bin:$PATH" \
  CARGO_HOME="$HOME/.cargo" \
  RUSTUP_HOME="$HOME/.rustup" \
  GDK_BACKEND=x11 \
  DISPLAY="$DISPLAY" \
  XAUTHORITY="${XAUTHORITY:-$HOME/.Xauthority}" \
  npm run tauri dev