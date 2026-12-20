# Maintainer: Batsmg0869
pkgname=homework-planner
pkgver=1.0.0_beta.1
pkgrel=1
pkgdesc="Application de gestion de devoirs pour les étudiants (Rust natif)"
arch=('x86_64')
url="https://github.com/Batsmg0869/app-cours"
license=('MIT')
depends=('gtk3' 'alsa-lib' 'dbus' 'poppler' 'libxkbcommon')
makedepends=('rust' 'cargo')
source=()

build() {
  cd "$srcdir/.."
  cargo build --release --locked
}

package() {
  cd "$srcdir/.."
  install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
  install -dm755 "$pkgdir/usr/share/$pkgname"
  if [ -d "Cours" ]; then
    cp -r "Cours" "$pkgdir/usr/share/$pkgname/"
  fi
  install -Dm644 "data.json" "$pkgdir/usr/share/$pkgname/data.json"

  install -dm755 "$pkgdir/usr/share/applications"
  cat << EOF > "$pkgdir/usr/share/applications/$pkgname.desktop"
[Desktop Entry]
Name=HomeworkPlanner
Comment=Application de gestion de devoirs pour les étudiants
Exec=/usr/bin/$pkgname %U
Terminal=false
Type=Application
Icon=$pkgname
Categories=Office;Education;Utility;
StartupWMClass=com.batsmg0869.planner
EOF

  install -Dm644 "favicon.png" "$pkgdir/usr/share/icons/hicolor/256x256/apps/$pkgname.png"
}
