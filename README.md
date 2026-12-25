# Block Games

Console de jeux desktop locale, développée avec Rust, Tauri, TypeScript et HTML Canvas.

## Prérequis

- Rust et Cargo avec les outils de compilation requis par Tauri pour votre système
- Node.js 20.19 ou une version 22.12 et ultérieure compatible avec Vite
- npm

## Développement

```sh
npm ci
npm run tauri dev
```

## Compilation et vérifications

```sh
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

## Documentation

Le cahier des charges est disponible dans [docs/block-games-specifications.md](docs/block-games-specifications.md). Les phases sont réalisées et validées successivement.

La phase 0 configure l'application desktop. Les jeux et la navigation seront ajoutés dans les phases suivantes.

Auteur du jeu : elYoha17.
