# PTCG Professor

A Rust-based Pokémon TCG engine and toolkit.  

The eventual goal of this project is to create a machine learning
model that can interact with the simulator and learn to play the Pokemon Trading Card Game.

---

## Crates

- **core (professor-core)**  
  Core data structures for cards, attacks, effects, etc. shared across all modules

- **parser (professor-parser)**  
  Converts JSON input into card sets of card structures for use by the engine.

- **data (professor-data)**  
  Read and write per‑set `.bin` files with a simple index for constant‑time lookups.

- **engine (professor-engine)**  
  The core game engine that runs the simulation using inputs provided by the library consumer.
  