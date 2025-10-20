# Professor Data

Data processing utilities and CLI tools for managing Pokémon TCG card data in the PTCG Professor project.

[← Back to Main README](../../README.md)

---

## Overview

`professor-data` provides tools for converting JSON card data into optimized binary formats. This crate includes both a library for programmatic data processing and a command-line interface (CLI) tool for batch conversion and validation of card datasets.

### Key Features

- **JSON Parser**: Convert JSON card data to `professor-core` Card structures
- **Binary Encoding**: Efficient bitcode serialization for fast loading
- **CLI Tool**: `professor-data-cli` for managing card data files
- **Validation**: Test and verify compiled card data against source JSON

---

## Dependencies

- **professor-core** - Core data structures (local path dependency)
- **thiserror** (2) - Error handling derive macros
- **serde_json** (1.0) - JSON parsing for card data
- **clap** (4.5.47) - CLI argument parsing (optional, for binary)
- **bitcode** (0.6.7) - Binary serialization (optional)

---

## Features

### Feature Flags
- `bin` - Enables the CLI binary with clap command-line parsing

```toml
[dependencies]
professor-data = { version = "0.1.0" }                    # Library only
professor-data = { version = "0.1.0", features = ["bin"] } # With CLI
```

---

## Building

### Build the Library
```bash
cargo build --package professor-data
```

### Build the CLI Tool
```bash
cargo build --package professor-data --features bin
```

### Build Release Version
```bash
cargo build --package professor-data --features bin --release
```

---

## CLI Tool Usage

The `professor-data-cli` tool converts JSON card data to an efficient binary format.

### Build Command

Converts JSON card files to binary format:
```bash
cargo run --package professor-data --features bin --bin professor-data-cli -- build <input> [output] [OPTIONS]
```

**Arguments:**
- `<input>` - Path to JSON file or directory containing JSON card files
- `[output]` - Output path for binary file (default: `cards.bin`)

**Options:**
- `-f, --force` - Force overwrite existing output file
- `-t, --test` - Test compiled output after building (default: true)

**Example:**
```bash
cargo run --package professor-data --features bin --bin professor-data-cli -- build cards/ cards.bin --force
```

### Test Command

Validates compiled binary card data against raw JSON:
```bash
cargo run --package professor-data --features bin --bin professor-data-cli -- test <raw> [compiled]
```

**Arguments:**
- `<raw>` - Path to raw JSON card file or directory
- `[compiled]` - Path to compiled binary file (default: `cards.bin`)

**Example:**
```bash
cargo run --package professor-data --features bin --bin professor-data-cli -- test cards/ cards.bin
```

---

## Testing

### Run Tests
```bash
cargo test --package professor-data
```

### Run Tests with Output
```bash
cargo test --package professor-data -- --nocapture
```

---

## Module Structure

```
professor-data/
├── src/
│   ├── lib.rs          # Library entry point
│   ├── main.rs         # CLI binary entry point
│   ├── parser.rs       # JSON to Card parsing logic
│   └── ...
└── Cargo.toml
```

---

## Related Crates

- [professor-core](../professor-core/README.md) - Core data structures
- [professor-engine](../professor-engine/README.md) - Game engine implementation
- [professor-client-gui](../professor-client-gui/README.md) - GUI client

---

## License

<!-- TODO: Add license information -->

See [main README](../../README.md#license) for license information.

---

**Part of the [PTCG Professor](../../README.md) project**
