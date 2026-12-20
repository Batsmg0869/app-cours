# Guide des Commandes Rust (HomeworkPlanner)

Ce fichier récapitule les commandes essentielles pour développer, tester et compiler l'application **100% Rust natif** (`eframe` / `egui`).

---

## 1. Lancer l'application en développement
```bash
cargo run
```

## 2. Vérifier et lancer les tests unitaires
```bash
cargo check
cargo test
```

## 3. Compiler le binaire optimisé (Release)
```bash
cargo build --release
```
Le binaire natif est généré dans `target/release/homework-planner`.

## 4. Générer le paquet Arch Linux / CachyOS (.pkg.tar.zst)
```bash
bash build-arch.sh
```
Le paquet Pacman et les archives portables sont créés dans `out/make/arch/`.

Pour installer :
```bash
sudo pacman -U out/make/arch/homework-planner-1.0.0_beta.1-1-x86_64.pkg.tar.zst
```

Pour désinstaller :
```bash
sudo pacman -R homework-planner
```

## 5. Compiler pour Windows
Depuis Windows :
```bash
cargo build --release
```
Ou en cross-compilation depuis Linux avec `rustup` et MinGW. Le script installe la cible Rust si elle manque :
```bash
bash build-windows.sh
```
Si nécessaire, installe d'abord le compilateur MinGW (`mingw-w64-gcc` sur Arch ou `gcc-mingw-w64-x86-64` sur Debian/Ubuntu).
