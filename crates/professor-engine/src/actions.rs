use professor_core::card::EnergyType;

#[derive(Debug)]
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
    }, // Always plays to bench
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
    },
    Retreat {
        energy_indices: Vec<u8>,
    }, // Indices of energy to discard from active Pokemon

    // Turn management
    EndTurn,
    Pass, // Skip optional action
}

#[derive(Debug)]
pub enum PokemonTarget {
    Active,
    Bench(u8), // Bench index (0-4)
}

#[derive(Debug)]
pub enum ChoiceSpec {
    // Card drawing and setup
    Draw(u8),
    Prize(u8),

    // Pokemon choices
    PlayStarterPokemon {
        hand_indices: Vec<u8>,
    },
    PlayBasicPokemon {
        hand_indices: Vec<u8>,
        bench_slots_available: u8,
    },
    EvolvePokemon {
        hand_indices: Vec<u8>,
        valid_targets: Vec<PokemonTarget>,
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
    },

    // Turn management
    EndTurn,
    Pass,
}

#[derive(Debug)]
pub struct AttackChoice {
    pub attack_index: u8,
    pub attack_name: String,
    pub energy_cost: Vec<EnergyType>,
    pub damage: u16,
}

// Game phases to track what actions are available
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GamePhase {
    Setup,       // Initial Pokemon placement and prize card setup
    TurnStart,   // Mandatory draw phase
    MainPhase,   // Main gameplay actions
    AttackPhase, // Attack selection and resolution
    TurnEnd,     // End of turn cleanup
}
