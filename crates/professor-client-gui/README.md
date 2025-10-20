# Professor Client GUI

GUI client for the PTCG Professor Pokémon Trading Card Game engine, built with egui and eframe.

[← Back to Main README](../../README.md)

---

## Overview

`professor-client-gui` provides a graphical interface for playing and testing Pokémon TCG matches. Built with egui (immediate-mode GUI framework) and eframe (cross-platform window management).

### Key Features

- Setup window for configuring game parameters and player decks
- Game board with visual card rendering
- Hover-based card magnification
- Discard pile modal viewer with scroll support
- Image asset loading via egui_extras

---

## Building and Running

### Build
```bash
cargo build --package professor-client-gui --release
```

### Run
```bash
cargo run --package professor-client-gui --release
```

### Enable Debug Logging
```bash
# Unix/Linux/macOS
RUST_LOG=debug cargo run --package professor-client-gui

# Windows PowerShell
$env:RUST_LOG="debug"; cargo run --package professor-client-gui
```

---

## Module Structure

```
professor-client-gui/
├── src/
│   ├── lib.rs              # Library entry point
│   ├── main.rs             # Application entry point
│   ├── app.rs              # Main application state and window routing
│   ├── setup_window.rs     # Game setup interface
│   ├── game_window.rs      # Game board interface
│   ├── widgets.rs          # Custom widget exports
│   └── widgets/            # Custom widget implementations
├── assets/                 # Images and resources
└── Cargo.toml
```

---

## Platform Support

- [x] Windows, macOS, Linux
- [ ] WASM, iOS, Android (not currently supported)

---

## Related Crates

- [professor-core](../professor-core/README.md) - Core data structures
- [professor-data](../professor-data/README.md) - Data processing and CLI tools
- [professor-engine](../professor-engine/README.md) - Game engine implementation

---

**Part of the [PTCG Professor](../../README.md) project**
