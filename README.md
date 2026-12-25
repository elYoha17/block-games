# Block Games

A local desktop game console built with Rust, Tauri, TypeScript, and HTML Canvas.

## Prerequisites

- Rust and Cargo
- On Windows, the Rust MSVC toolchain, Visual Studio C++ build tools, and the Windows SDK
- Microsoft Edge WebView2 Runtime on Windows
- Node.js 20.19 or 22.12 and later versions compatible with Vite
- npm

## Development

```sh
npm ci
npm run tauri dev
```

## Build and checks

```sh
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri build
```

The Tauri production build writes files to `src-tauri/target/release/`.
Installers are placed in its `bundle/` directory. The first build may download
installer creation tools.

## Documentation

The [specifications](docs/block-games-specifications.md) define the project
requirements. The [roadmap](docs/block-games-roadmap.md) tracks progress and
validation for each step.

Phase 0 sets up the desktop application. Games and navigation will be added in
later phases.

Game author: elYoha17.
