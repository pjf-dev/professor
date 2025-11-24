use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Action {
    // Card drawing and setup
    Draw(u8),
    Prize(Vec<u8>), // Index of prize cards to take

    // Pokemon actions
    PlayStarterPokemon {
        hand_index: u8,
    },
    PlayBasicPokemon {
        hand_index: u8,
        bench_index: u8,
    },
    EvolvePokemon {
        hand_index: u8,
        target_pokemon: PokemonTarget,
    },
    SetActiveFromBench {
        bench_index: u8,
    },

    // Energy actions
    AttachEnergy {
        hand_index: u8,
        target_pokemon: PokemonTarget,
    },

    // Trainer actions
    PlayItem {
        hand_index: u8,
    },
    PlaySupporter {
        hand_index: u8,
    },
    PlayStadium {
        hand_index: u8,
    },
    AttachTool {
        hand_index: u8,
        target_pokemon: PokemonTarget,
    },

    // Battle actions
    Attack {
        attack_index: u8,
        target_pokemon: PokemonTarget,
    },
    Retreat {
        energy_indices: Vec<u8>,
        bench_index: u8,
    }, // Indices of energy to discard from active Pokemon

    // Turn management
    Pass,

    Resign,
    Panic, // Designates agent is in a panic state and game should end abruptly
}

#[derive(Debug, Clone)]
pub enum ChoiceSpec {
    // Card drawing and setup
    Draw(u8, u8), // (min, max)
    Prize(u8),    // count, available prize idxes

    // Pokemon choices
    PlayStarterPokemon {
        hand_indices: Vec<u8>,
    },
    PlayBasicPokemon {
        hand_indices: Vec<u8>,
        bench_slots_available: Vec<u8>,
    },
    EvolvePokemon {
        /// Hand index + list of available targets
        evolution_choices: HashMap<u8, Vec<PokemonTarget>>,
    },
    SetActiveFromBench {
        bench_indices: Vec<u8>,
    },

    // Energy choices
    AttachEnergy {
        hand_indices: Vec<u8>,
        valid_targets: Vec<PokemonTarget>,
    },

    // Trainer choices
    PlayItem {
        hand_indices: Vec<u8>,
    },
    PlaySupporter {
        hand_indices: Vec<u8>,
    },
    PlayStadium {
        hand_indices: Vec<u8>,
    },
    AttachTool {
        hand_indices: Vec<u8>,
        valid_targets: Vec<PokemonTarget>,
    },

    // Battle choices
    Attack {
        available_attacks: Vec<AttackChoice>,
    },
    Retreat {
        required_energy: u8,
        bench_indices: Vec<u8>,
    },

    // Turn management
    Pass,
}

#[derive(Debug, Clone)]
pub struct AttackChoice {
    pub attack_index: u8,
    pub target: Vec<PokemonTarget>,
    pub energy_cost: u8,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum PokemonTarget {
    PlayerActive,
    OpponentActive,
    PlayerBench(u8), // Bench index (0-4)
    OpponentBench(u8),
    PlayerHand(u8), // Hand index
    OpponentHand(u8),
    PlayerDiscard,
    OpponentDiscard,
    PlayerDeck,
    OpponentDeck,
    PlayerPrize(u8), // Prize index
    OpponentPrize(u8),
    PlayerDiscardModal(u8),
    OpponentDiscardModal(u8),
}
