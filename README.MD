# PTCG Professor

A Rust-based Pokémon Trading Card Game (TCG) engine and toolkit for simulation and AI development.

The eventual goal of this project is to create a machine learning model that can interact with the simulator and learn to play the Pokémon Trading Card Game.

---

## Table of Contents

- [Overview](#overview)
- [Crates](#crates)
- [Requirements](#requirements)
- [Quick Start](#quick-start)
- [Building the Project](#building-the-project)
- [Testing](#testing)
- [Project Structure](#project-structure)
- [Development Resources](#development-resources)
- [License](#license)

---

## Overview

Professor is a Rust workspace containing four crates that work together to provide a complete Pokémon TCG simulation environment:

- **[professor-core](crates/professor-core/README.md)** - Core data structures and types
- **[professor-data](crates/professor-data/README.md)** - Data processing utilities and CLI tools
- **[professor-engine](crates/professor-engine/README.md)** - Game engine and simulation
- **[professor-client-gui](crates/professor-client-gui/README.md)** - GUI client for playing and testing the game

---

## Crates

### [professor-core](crates/professor-core/README.md)
Core data structures for cards, attacks, effects, and status conditions. Provides `Card`, `Pokemon`, `Energy`, `Trainer` types, `CardDB` for card database management, and `StatusFlags` for efficient status tracking.

**[→ Read professor-core documentation](crates/professor-core/README.md)**

### [professor-data](crates/professor-data/README.md)
Data processing utilities for converting JSON card data to optimized binary format. Includes a CLI tool (`professor-data-cli`) for data management, validation, and testing.

**[→ Read professor-data documentation](crates/professor-data/README.md)**

### [professor-engine](crates/professor-engine/README.md)
Game engine that simulates Pokémon TCG matches. Features step-based game loop, `PlayerAgent` trait for AI integration, observable game state, action validation, mulligan handling, and efficient state differentials.

**[→ Read professor-engine documentation](crates/professor-engine/README.md)**

### [professor-client-gui](crates/professor-client-gui/README.md)
GUI client built with egui/eframe for playing and testing Pokémon TCG matches. Provides visual interface for interacting with the game engine, including setup windows, game board rendering, and card interactions.

**[→ Read professor-client-gui documentation](crates/professor-client-gui/README.md)**

---

## Technology Stack

- **Language**: Rust (Edition 2024)
- **Package Manager**: Cargo
- **Workspace Resolver**: Version 3

---

## Requirements

- **Rust toolchain**: 1.85.0 or later (required for Rust edition 2024)
- **Operating System**: Windows, macOS, or Linux

To check your Rust version:
```bash
rustc --version
```

To update Rust:
```bash
rustup update stable
```

---

## Quick Start

1. **Clone the repository**:
```bash
git clone <repository-url>
cd professor
```

2. **Build all crates**:
```bash
cargo build --workspace
```

3. **Run tests**:
```bash
cargo test --workspace
```

4. **Build optimized release version**:
```bash
cargo build --workspace --release
```

For detailed instructions on individual crates, see their respective README files:
- [professor-core documentation](crates/professor-core/README.md)
- [professor-data documentation](crates/professor-data/README.md)
- [professor-engine documentation](crates/professor-engine/README.md)
- [professor-client-gui documentation](crates/professor-client-gui/README.md)

---

## Building the Project

### Build All Crates
```bash
cargo build --workspace
```

### Build Release Version
With aggressive optimizations (LTO, single codegen unit, panic=abort):
```bash
cargo build --workspace --release
```

### Build Specific Crate
See individual crate documentation:
- [Building professor-core](crates/professor-core/README.md#building)
- [Building professor-data](crates/professor-data/README.md#building)
- [Building professor-engine](crates/professor-engine/README.md#building)
- [Building professor-client-gui](crates/professor-client-gui/README.md#building-and-running)

---

## Testing

### Run All Tests
```bash
cargo test --workspace
```

### Run Tests with Output
```bash
cargo test --workspace -- --nocapture
```

### Linting
```bash
cargo clippy --workspace
```

For crate-specific testing instructions, see:
- [Testing professor-core](crates/professor-core/README.md#testing)
- [Testing professor-data](crates/professor-data/README.md#testing)
- [Testing professor-engine](crates/professor-engine/README.md#testing)

---

## Project Structure

```
professor/
├── Cargo.toml                      # Workspace configuration
├── Cargo.lock                      # Dependency lock file
├── README.md                       # This file
├── docs/                           # Additional documentation
├── crates/
│   ├── professor-core/             # Core data structures
│   │   ├── README.md               # Core documentation
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── professor-data/             # Data processing and CLI
│   │   ├── README.md               # Data tools documentation
│   │   ├── Cargo.toml
│   │   └── src/
│   ├── professor-engine/           # Game engine
│   │   ├── README.md               # Engine documentation
│   │   ├── Cargo.toml
│   │   └── src/
│   └── professor-client-gui/       # GUI client
│       ├── README.md               # GUI documentation
│       ├── Cargo.toml
│       ├── assets/                 # Images and resources
│       └── src/
└── target/                         # Build output (gitignored)
```

For detailed information about each crate, see their respective README files:
- [professor-core/README.md](crates/professor-core/README.md)
- [professor-data/README.md](crates/professor-data/README.md)
- [professor-engine/README.md](crates/professor-engine/README.md)
- [professor-client-gui/README.md](crates/professor-client-gui/README.md)

---

## Development Resources

- **Crate Documentation**: Each crate provides detailed documentation within their own README file
- **Additional Documentation**: Found in the `/docs` directory

### Debugging

Standard Rust environment variables for debugging:
```bash
# Enable backtrace on panic (Windows PowerShell)
$env:RUST_BACKTRACE=1

# Full backtrace
$env:RUST_BACKTRACE="full"
```

---

## License

<!-- TODO: Add license information -->

  