# PTCG Professor

A Rust-based Pokémon TCG engine and toolkit.  

The eventual goal of this project is to create a machine learning
model that can interact with the simulator and learn to play the Pokemon Trading Card Game.

---

## Crates

- **core (professor-core)**
  - Core data structures for cards, attacks, effects, etc. shared across all modules

- **data (professor-data)**
  - Convert JSON input into card structures provided by professor-core, including parsing rules, abilities,
    and other textual move data for later use by the game engine. 
  - Convert card sets to an efficient binary format for fast loading by the game engine.
  - Provides a cli tool for converting card sets to the binary format.

- **engine (professor-engine)**
  - The core game engine that runs the simulation using inputs provided by the library consumer.
  