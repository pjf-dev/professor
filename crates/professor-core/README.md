# Professor Core

Core data structures and types for the PTCG Professor Pokémon Trading Card Game engine.

[← Back to Main README](../../README.md)

---

## Overview

`professor-core` provides the foundational data structures used across the entire Professor TCG toolkit. This crate contains card definitions, type systems, and utilities that are shared between the data processing pipeline and game engine.

### Key Features

- **Card Types**: `Card`, `Pokemon`, `Energy`, `Trainer` structures
- **Card Database**: `CardDB` for managing collections of cards
- **Status System**: `StatusFlags` using bitflags for efficient status condition tracking
- **Serialization**: Optional bitcode support for binary serialization
- **String Interning**: Efficient string storage and reuse

---

## Dependencies

- **bitflags** (2.9.4) - Efficient bitflag types for status conditions
- **indexmap** (2.11.0) - Ordered hash maps
- **bitcode** (0.6.7) - Binary serialization (optional)

---

## Features

### Default Features
- `bitcode` - Enables bitcode serialization support (enabled by default)

### Feature Flags
```toml
[dependencies]
professor-core = { version = "0.1.0" }  # Without bitcode
professor-core = { version = "0.1.0", features = ["bitcode"] }    # Explicit bitcode
```

---

## Building

### Build the Crate
```bash
cargo build --package professor-core
```

### Build Release Version
```bash
cargo build --package professor-core --release
```

### Build Without Default Features
```bash
cargo build --package professor-core --no-default-features
```

---

## Testing

### Run Tests
```bash
cargo test --package professor-core
```

### Run Specific Test
```bash
cargo test --package professor-core test_basic_energy_card_creation
```

### Run Tests with Output
```bash
cargo test --package professor-core -- --nocapture
```

---

## Module Structure

```
professor-core/
├── src/
│   ├── lib.rs          # Library entry point
│   ├── card.rs         # Card types (Pokemon, Energy, Trainer)
│   ├── interner.rs     # String interning utilities
│   └── ...
└── Cargo.toml
```

---

## Related Crates

- [professor-data](../professor-data/README.md) - Data processing and CLI tools
- [professor-engine](../professor-engine/README.md) - Game engine implementation
- [professor-client-gui](../professor-client-gui/README.md) - GUI client

---

## License

<!-- TODO: Add license information -->

See [main README](../../README.md#license) for license information.

---

**Part of the [PTCG Professor](../../README.md) project**
