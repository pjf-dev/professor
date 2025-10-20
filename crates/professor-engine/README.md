# Professor Engine

Game engine implementation for simulating Pokémon Trading Card Game matches in the PTCG Professor project.

[← Back to Main README](../../README.md)

---

## Overview

`professor-engine` provides a complete game engine for simulating Pokémon TCG matches. The engine follows a step-based game loop architecture and supports AI agent integration through the `PlayerAgent` trait, making it suitable for machine learning applications and bot development.

### Key Features

- **Step-based Game Loop**: Process game actions one step at a time with clear state transitions
- **Agent System**: `PlayerAgent` trait for integrating AI players and bots
- **Observable State**: Agents receive partial game state information (what they can see)
- **Action Validation**: Automatic validation of legal moves
- **Mulligan Handling**: Complete mulligan system with proper rule enforcement
- **State Differentials**: Efficient game state updates using diffs instead of full state copies
- **Random Events**: Built-in random number generation for card drawing, coin flips, etc.

---

## Dependencies

- **professor-core** - Core data structures (local path dependency)
- **rand** (0.9.2) - Random number generation for game mechanics

---

## Architecture

### Game Loop

The engine follows a step-based architecture:

1. **Get Legal Moves**: Query available actions for the current player
2. **Agent Decision**: Agent selects an action via `PlayerAgent` trait
3. **Execute Step**: Call `step()` function with agent's choice
4. **Update Agents**: Both agents receive `StepResult` with state changes
5. **Repeat**: Continue until game ends

### Agent System

Agents implement the `PlayerAgent` trait and receive:
- `StepResult::Init(ObservedGameState)` - Initial game state at start
- `StepResult::Mulligan(Vec<Card>)` - Mulligan information when opponent mulligans
- `StepResult::Success(Vec<Diff>)` - State changes after successful actions
- `StepResult::Update(Vec<Diff>)` - State changes from opponent actions
- `StepResult::End(Option<PlayerID>)` - Game end with winner (None = draw)
- `StepResult::Rejected` - Action was invalid

### State Observation

Agents receive an `ObservedGameState` which contains only information visible to that player:
- Their own hand, deck size, prizes
- Their own benched and active Pokémon
- Opponent's visible information (active Pokémon, bench, discard)
- Shared state (stadium, turn phase, etc.)

### Differentials (Diffs)

Instead of sending the full game state after each action, the engine sends state differentials:
- `PlayerHand` / `OpponentHand` - Cards added/removed from hands
- `PlayerBench` / `OpponentBench` - Bench changes
- `PlayerActive` / `OpponentActive` - Active Pokémon changes
- `PokemonDiff` - Health changes, status conditions
- And more...

---

## Building

### Build the Crate
```bash
cargo build --package professor-engine
```

### Build Release Version
```bash
cargo build --package professor-engine --release
```

---

## Testing

### Run Tests
```bash
cargo test --package professor-engine
```

### Run Tests with Output
```bash
cargo test --package professor-engine -- --nocapture
```

---

## Module Structure

```
professor-engine/
├── src/
│   ├── lib.rs              # Library entry point
│   ├── game.rs             # Main game loop and game struct
│   ├── game_state.rs       # Game state management
│   ├── actions.rs          # Player actions and phases
│   ├── observation.rs      # Observable game state for agents
│   ├── step_result.rs      # Game step results and diffs
│   └── ...
└── Cargo.toml
```

---

## Related Crates

- [professor-core](../professor-core/README.md) - Core data structures
- [professor-data](../professor-data/README.md) - Data processing and CLI tools
- [professor-client-gui](../professor-client-gui/README.md) - GUI client

---

## Development Status

### Current Features
- Basic game loop and state management
- Agent system with observable state
- Action validation framework
- Mulligan system
- State differential system

### TODO / In Progress
- Complete action implementations for all card types
- Attack resolution and damage calculation
- Ability and effect system
- Complete ruleset implementation

---

## License

<!-- TODO: Add license information -->

See [main README](../../README.md#license) for license information.

---

**Part of the [PTCG Professor](../../README.md) project**
