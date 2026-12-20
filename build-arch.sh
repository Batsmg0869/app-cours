#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

export PATH="$HOME/.cargo/bin:$PATH"

PKG_NAME="homework-planner"
PKG_VER="1.0.0_beta.1"
PKG_REL="1"
PACMAN_ARCH="x86_64"
DIST_DIR="$SCRIPT_DIR/out"
ARCH_OUT_DIR="$DIST_DIR/make/arch"
PKG_DIR="$ARCH_OUT_DIR/pkg"
PORTABLE_DIR="$DIST_DIR/$PKG_NAME-linux-$PACMAN_ARCH"

echo "=================================================="
echo "  Build Rust pour Arch Linux / CachyOS ($PKG_NAME v$PKG_VER)"
echo "=================================================="

echo "🦀 Étape 1/3 : Compilation Rust (release)..."
cargo build --release

BIN_PATH="$SCRIPT_DIR/target/release/$PKG_NAME"
if [ ! -f "$BIN_PATH" ]; then
    echo "❌ Erreur : Binaire $BIN_PATH introuvable !"
    exit 1
fi

rm -rf "$ARCH_OUT_DIR" "$PORTABLE_DIR"
mkdir -p "$PKG_DIR/usr/bin"
mkdir -p "$PKG_DIR/usr/share/$PKG_NAME"
mkdir -p "$PKG_DIR/usr/share/applications"
mkdir -p "$PKG_DIR/usr/share/icons/hicolor/256x256/apps"
mkdir -p "$PORTABLE_DIR"

echo "📁 Étape 2/3 : Préparation de l'arborescence du paquet Arch..."

cp "$BIN_PATH" "$PKG_DIR/usr/bin/$PKG_NAME"
chmod 755 "$PKG_DIR/usr/bin/$PKG_NAME"

if [ -d "$SCRIPT_DIR/Cours" ]; then
    cp -r "$SCRIPT_DIR/Cours" "$PKG_DIR/usr/share/$PKG_NAME/"
    cp -r "$SCRIPT_DIR/Cours" "$PORTABLE_DIR/"
fi
cp "$SCRIPT_DIR/data.json" "$PKG_DIR/usr/share/$PKG_NAME/"
cp "$SCRIPT_DIR/data.json" "$PORTABLE_DIR/"
cp "$BIN_PATH" "$PORTABLE_DIR/"
cp "$SCRIPT_DIR/favicon.png" "$PKG_DIR/usr/share/icons/hicolor/256x256/apps/$PKG_NAME.png"

cat << EOF > "$PKG_DIR/usr/share/applications/$PKG_NAME.desktop"
[Desktop Entry]
Name=HomeworkPlanner
Comment=Application de gestion de devoirs pour les étudiants
Exec=/usr/bin/$PKG_NAME %U
Terminal=false
Type=Application
Icon=$PKG_NAME
Categories=Office;Education;Utility;
StartupWMClass=com.batsmg0869.planner
EOF

SIZE=$(du -sk "$PKG_DIR" | cut -f1)
BUILD_DATE=$(date -u +%s)

cat << EOF > "$PKG_DIR/.PKGINFO"
pkgname = $PKG_NAME
pkgver = $PKG_VER-$PKG_REL
pkgdesc = Application de gestion de devoirs pour les étudiants (Rust natif)
url = https://github.com/Batsmg0869/app-cours
builddate = $BUILD_DATE
packager = Batsmg0869
size = $((SIZE * 1024))
arch = $PACMAN_ARCH
license = MIT
depend = gtk3
depend = alsa-lib
depend = dbus
depend = poppler
depend = libxkbcommon
EOF

echo "🗜️  Étape 3/3 : Création du paquet pacman (.pkg.tar.zst) et des archives..."

PKG_FILE="$ARCH_OUT_DIR/$PKG_NAME-$PKG_VER-$PKG_REL-$PACMAN_ARCH.pkg.tar.zst"
cd "$PKG_DIR"
tar --owner=0 --group=0 --numeric-owner -cf - .PKGINFO usr | zstd -c -T0 -19 > "$PKG_FILE"

cd "$DIST_DIR"
tar -czf "$ARCH_OUT_DIR/$PKG_NAME-$PKG_VER-linux-$PACMAN_ARCH.tar.gz" "$PKG_NAME-linux-$PACMAN_ARCH"
if command -v 7z >/dev/null 2>&1; then
    7z a "$ARCH_OUT_DIR/$PKG_NAME-$PKG_VER-linux-$PACMAN_ARCH.zip" "$PKG_NAME-linux-$PACMAN_ARCH" >/dev/null
fi

rm -rf "$PKG_DIR"

echo "=================================================="
echo "✅ Build Rust terminé avec succès pour Arch / CachyOS !"
echo "=================================================="
echo "📄 Paquet Pacman : $PKG_FILE"
echo "📦 Archive Tar :   $ARCH_OUT_DIR/$PKG_NAME-$PKG_VER-linux-$PACMAN_ARCH.tar.gz"
echo ""
echo "🚀 Pour installer sur Arch / CachyOS :"
echo "   sudo pacman -U \"$PKG_FILE\""
echo "=================================================="
