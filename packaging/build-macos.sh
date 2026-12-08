#!/usr/bin/env bash
# Builds RustTerm.app for macOS (works on Intel and Apple Silicon Macs) and
# packs it into dist/RustTerm-macos.dmg
# Run on a Mac from the project folder:  bash packaging/build-macos.sh
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust is not installed. Install it with:"
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi
if ! xcode-select -p >/dev/null 2>&1; then
  echo "Apple's command line tools are needed. Install them with: xcode-select --install"
  exit 1
fi

VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"

echo "==> Building for Apple Silicon and Intel"
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin

APP="dist/RustTerm.app"
rm -rf "$APP" dist/RustTerm-macos.dmg
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create -output "$APP/Contents/MacOS/rustterm" \
  target/aarch64-apple-darwin/release/rustterm \
  target/x86_64-apple-darwin/release/rustterm

echo "==> Making the icon"
ICONSET="$(mktemp -d)/rustterm.iconset"
mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -z $s $s packaging/rustterm.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d packaging/rustterm.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/rustterm.icns"

sed "s/__VERSION__/${VERSION}/g" packaging/Info.plist > "$APP/Contents/Info.plist"

# Ad-hoc signature so macOS accepts the universal binary.
codesign --force --deep --sign - "$APP"

echo "==> Making the disk image"
# The image shows the app next to a shortcut to Applications, so installing is a drag.
STAGE="dist/dmg-stage"
rm -rf "$STAGE"
mkdir -p "$STAGE"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
rm -f dist/RustTerm-macos.dmg
hdiutil create -volname "RustTerm ${VERSION}" -srcfolder "$STAGE" -ov -format UDZO dist/RustTerm-macos.dmg
rm -rf "$STAGE"
echo "==> Done: dist/RustTerm-macos.dmg"
echo "    The app isn't signed with an Apple developer certificate: the first time,"
echo "    right-click RustTerm.app and choose Open."
