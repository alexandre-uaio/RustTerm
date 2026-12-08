#!/usr/bin/env bash
# Builds the Debian/Ubuntu package: dist/RustTerm-linux-<arch>.deb
# Works on Ubuntu, Debian, Linux Mint, Pop!_OS, elementary OS, Zorin and other
# Debian-based systems. Run from the project folder (the one with Cargo.toml):
#
#   bash packaging/build-deb.sh
#
# Install the result with:  sudo apt install ./dist/RustTerm-linux-amd64.deb
# (or double-click it).  Remove with:  sudo apt remove rustterm
set -euo pipefail
cd "$(dirname "$0")/.."

for tool in dpkg-deb dpkg; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "This script needs $tool: run it on Ubuntu, Debian or a derivative."
    exit 1
  fi
done

VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"([^"]+)".*/\1/')"
ARCH="$(dpkg --print-architecture)"
BIN="target/release/rustterm"

if [ ! -x "$BIN" ] || [ "${REBUILD:-0}" = "1" ]; then
  echo "==> Building RustTerm $VERSION (release)"
  SKIP_DEPS="${SKIP_DEPS:-0}" bash packaging/build-linux.sh
fi

# Libraries the program links to directly (libc, libgcc), worked out from the
# binary itself; the window and graphics libraries are loaded at run time, so
# they are listed by hand.
SHLIBS=""
if command -v dpkg-shlibdeps >/dev/null 2>&1; then
  TMP="$(mktemp -d)"
  mkdir -p "$TMP/debian"
  touch "$TMP/debian/control"
  ABS_BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"
  SHLIBS="$(cd "$TMP" && dpkg-shlibdeps -O "$ABS_BIN" 2>/dev/null | sed -n 's/^shlibs:Depends=//p')" || true
  rm -rf "$TMP"
fi
[ -n "$SHLIBS" ] || SHLIBS="libc6 (>= 2.35), libgcc-s1"
DEPENDS="$SHLIBS, libgl1, libegl1, libxkbcommon0, libx11-6, libxcursor1, libxrandr2, libxi6, libwayland-client0, libwayland-egl1"

PKG="dist/deb/rustterm_${VERSION}_${ARCH}"
rm -rf "$PKG"
mkdir -p "$PKG/DEBIAN" \
         "$PKG/usr/bin" \
         "$PKG/usr/share/applications" \
         "$PKG/usr/share/icons/hicolor/512x512/apps" \
         "$PKG/usr/share/pixmaps" \
         "$PKG/usr/share/metainfo" \
         "$PKG/usr/share/doc/rustterm"

install -m 755 "$BIN" "$PKG/usr/bin/rustterm"
install -m 644 packaging/rustterm.desktop "$PKG/usr/share/applications/rustterm.desktop"
install -m 644 packaging/rustterm.png "$PKG/usr/share/icons/hicolor/512x512/apps/rustterm.png"
install -m 644 packaging/rustterm.png "$PKG/usr/share/pixmaps/rustterm.png"

# Store listing (shown by Ubuntu Software / GNOME Software when opening the .deb)
sed "s/__VERSION__/$VERSION/; s/__DATE__/$(date -u +%Y-%m-%d)/" packaging/rustterm.metainfo.xml \
  > "$PKG/usr/share/metainfo/br.com.uaio.rustterm.metainfo.xml"
chmod 644 "$PKG/usr/share/metainfo/br.com.uaio.rustterm.metainfo.xml"

cat > "$PKG/usr/share/doc/rustterm/copyright" <<EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: RustTerm
Upstream-Contact: Alexandre Souza <alexandre@uaio.com.br>
Source: https://github.com/alexandre-uaio/RustTerm

Files: *
Copyright: 2026 Alexandre Souza
License: MIT

License: MIT
$(sed 's/^$/./; s/^/ /' LICENSE 2>/dev/null || echo " See https://opensource.org/licenses/MIT")
EOF
gzip -9n -c CHANGELOG.md > "$PKG/usr/share/doc/rustterm/changelog.gz"
chmod 644 "$PKG/usr/share/doc/rustterm/"*

SIZE_KB="$(du -sk "$PKG/usr" | cut -f1)"
cat > "$PKG/DEBIAN/control" <<EOF
Package: rustterm
Version: $VERSION
Section: net
Priority: optional
Architecture: $ARCH
Maintainer: Alexandre Souza <alexandre@uaio.com.br>
Installed-Size: $SIZE_KB
Depends: $DEPENDS
Recommends: openssh-client, xdg-desktop-portal
Homepage: https://github.com/alexandre-uaio/RustTerm
Description: Terminals, SSH, SFTP and SSH tunnels in one window
 RustTerm is a fast tabbed terminal and SSH toolbox written in Rust.
 .
  * local terminals in tabs, split view and MultiExec (type in all at once)
  * saved SSH sessions in folders, with quick connect
  * remote file browser (SFTP): upload, download, rename and edit on the server
  * local, remote and dynamic (SOCKS) SSH tunnels
  * port scanner, SSH key generator and macros
  * session export and import between computers
  * English and Brazilian Portuguese interface
EOF

find "$PKG" -type d -exec chmod 755 {} +
mkdir -p dist
OUT="dist/RustTerm-linux-${ARCH}.deb"
dpkg-deb --build --root-owner-group "$PKG" "$OUT"
echo "==> Done: $OUT"
dpkg-deb --info "$OUT" | sed -n '1,20p'
