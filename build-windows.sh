#!/bin/bash
set -e

echo "=================================================="
echo "   Génération du build Windows Rust (x86_64)       "
echo "=================================================="

export PATH="$HOME/.cargo/bin:$PATH"

WINDOWS_TARGET="x86_64-pc-windows-gnu"
WINDOWS_OUTPUT="target/$WINDOWS_TARGET/release/homework-planner.exe"

if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "cygwin" || "$OSTYPE" == "win32" ]]; then
    cargo build --release --locked
    mkdir -p out/win32-x64
    cp target/release/homework-planner.exe out/win32-x64/
else
    if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
        echo "❌ Compilateur MinGW manquant (x86_64-w64-mingw32-gcc)."
        echo "   Arch Linux : sudo pacman -S mingw-w64-gcc"
        echo "   Debian/Ubuntu : sudo apt install gcc-mingw-w64-x86-64"
        exit 1
    fi

    if ! command -v rustup >/dev/null 2>&1; then
        echo "❌ rustup est requis pour installer la cible Windows $WINDOWS_TARGET."
        exit 1
    fi

    if ! rustup target list --installed | grep -Fxq "$WINDOWS_TARGET"; then
        echo "📥 Installation de la cible Rust $WINDOWS_TARGET..."
        rustup target add "$WINDOWS_TARGET"
    fi

    cargo build --release --locked --target "$WINDOWS_TARGET"
    mkdir -p out/win32-x64
    cp "$WINDOWS_OUTPUT" out/win32-x64/
fi

if [ -d Cours ]; then
    cp -r Cours out/win32-x64/
fi
cp data.json out/win32-x64/

echo ""
echo "✅ Build Windows terminé avec succès !"
echo "📁 L'exécutable se trouve dans : out/win32-x64/homework-planner.exe"
echo "=================================================="
