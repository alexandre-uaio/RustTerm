#!/usr/bin/env bash
# Installs RustTerm for the current user (no administrator rights needed).
set -euo pipefail
cd "$(dirname "$0")"
BIN="$HOME/.local/bin"
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/512x512/apps"
mkdir -p "$BIN" "$APPS" "$ICONS"
install -m 755 rustterm "$BIN/rustterm"
install -m 644 rustterm.png "$ICONS/rustterm.png"
sed "s|^Exec=.*|Exec=$BIN/rustterm|" rustterm.desktop > "$APPS/rustterm.desktop"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" || true
echo "RustTerm installed. Find it in your applications menu, or run: $BIN/rustterm"
