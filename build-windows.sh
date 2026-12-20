#!/bin/bash
set -e

echo "=================================================="
echo "   Génération du build Windows Rust (x86_64)       "
echo "=================================================="

export PATH="$HOME/.cargo/bin:$PATH"

if [[ "$OSTYPE" == "msys" || "$OSTYPE" == "cygwin" || "$OSTYPE" == "win32" ]]; then
    cargo build --release
    mkdir -p out/win32-x64
    cp target/release/homework-planner.exe out/win32-x64/
else
    cargo build --release --target x86_64-pc-windows-gnu
    mkdir -p out/win32-x64
    cp target/x86_64-pc-windows-gnu/release/homework-planner.exe out/win32-x64/
fi

cp -r Cours out/win32-x64/ 2>/dev/null || true
cp data.json out/win32-x64/

echo ""
echo "✅ Build Windows terminé avec succès !"
echo "📁 L'exécutable se trouve dans : out/win32-x64/homework-planner.exe"
echo "=================================================="
