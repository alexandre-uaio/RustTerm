#!/usr/bin/env bash
# Builds RustTerm for Linux and packs it into dist/RustTerm-linux-<arch>.tar.gz
# Run from the project folder (the one with Cargo.toml):  bash packaging/build-linux.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# System libraries needed to build the window (Debian/Ubuntu names).
if command -v apt-get >/dev/null 2>&1 && [ "${SKIP_DEPS:-0}" != "1" ]; then
  echo "==> Installing build libraries (asks for your password once)"
  sudo apt-get update
  sudo apt-get install -y build-essential pkg-config libxkbcommon-dev libgl1-mesa-dev \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libwayland-dev libx11-dev
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust is not installed. Install it with:"
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi

echo "==> Building (release)"
cargo build --release

ARCH="$(uname -m)"
OUT="dist/RustTerm-linux-${ARCH}"
rm -rf "$OUT"
mkdir -p "$OUT"
cp target/release/rustterm "$OUT/"
cp packaging/rustterm.png "$OUT/"
cp packaging/rustterm.desktop "$OUT/"
cp packaging/install-linux.sh "$OUT/install.sh"
chmod +x "$OUT/rustterm" "$OUT/install.sh"
tar -C dist -czf "dist/RustTerm-linux-${ARCH}.tar.gz" "RustTerm-linux-${ARCH}"
echo "==> Done: dist/RustTerm-linux-${ARCH}.tar.gz"
echo "    Unpack it and run ./install.sh to add RustTerm to the applications menu,"
echo "    or just run ./rustterm"
