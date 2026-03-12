use crate::game_state::GPokemon;
use crate::{GEnergy, GTrainer};
use professor_core::types::{SharedCard, StatusFlags};

pub enum StepResult {
    // Init(ObservedGameState<'a>),      // Initial game state
    PlayerMulligan(Vec<Vec<SharedCard>>), // Indicates player mulliganed and shows each hand that was mulliganed
    OpponentMulligan(Vec<Vec<SharedCard>>), // Same as above but for opponent
    Success(Vec<Diff>),                   // Diff'd game state
    Update(Vec<Diff>), // Simply indicates an update to the game state, usually in response to opponent action
    End(Option<bool>), // bool indicating if the player won, None indicates draw
    Rejected,          // TODO: Add reason
}

#[derive(Clone, Debug)]
pub enum Diff {
    None,
    PlayerHand(CardVecDiff),
    OpponentHand(i8), // Number of cards added or removed from opponent hand
    PlayerBench(BenchDiff),
    OpponentBench(BenchDiff),
    PlayerActive(ActiveDiff),
    OpponentActive(ActiveDiff),
    PlayerDiscard(CardVecDiff),
    OpponentDiscard(CardVecDiff),
    Stadium(Option<SharedCard>),
    PlayerPrize(Vec<u8>), // idxes taken
    OpponentPrize(Vec<u8>),
}
impl Diff {
    /// Sanitizes a Diff result to report updates to the other player
    pub fn sanitize(&self) -> Diff {
        match self {
            Diff::None => Diff::None,
            Diff::PlayerHand(card_diff) => {
                let changed: i8 = match card_diff {
                    CardVecDiff::Added(cards) => cards.len() as i8,
                    CardVecDiff::Removed(cards) => -(cards.len() as i8),
                };
                Diff::OpponentHand(changed)
            }
            Diff::PlayerBench(card_diff) => Diff::OpponentBench(card_diff.clone()),
            Diff::PlayerActive(card_diff) => Diff::OpponentActive(card_diff.clone()),
            Diff::PlayerDiscard(card_diff) => Diff::OpponentDiscard(card_diff.clone()),
            Diff::Stadium(card_diff) => Diff::Stadium(card_diff.clone()),
            Diff::PlayerPrize(prizes_taken) => Diff::OpponentPrize(prizes_taken.clone()),
            // Opponent Diffs explicitly set to none as they should've been reported in
            // unsanitized form to the player whose action caused the initial diff
            Diff::OpponentHand(_)
            | Diff::OpponentBench(_)
            | Diff::OpponentDiscard(_)
            | Diff::OpponentActive(_)
            | Diff::OpponentPrize(_) => Diff::None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum CardVecDiff {
    Added(Vec<SharedCard>), // Cards added to vec
    Removed(Vec<usize>),    // Indices of cards removed from vec
}

#[derive(Clone, Debug)]
pub enum ActiveDiff {
    Added(GPokemon),
    Retreated,
    Changed(Vec<PokemonDiff>),
    Knockout,
}

#[derive(Clone, Debug)]
pub enum BenchDiff {
    Added(usize, GPokemon),
    Removed(usize),
    Changed(usize, Vec<PokemonDiff>),
    Knockout(usize),
}

#[derive(Clone, Debug)]
pub enum PokemonDiff {
    Health(i16),                // Add or sub health
    Status(StatusFlags),        // Add or remove status, user must XOR with previous flags
    EnergyAttached(GEnergy),    // Energy card attached
    EnergyDetached(Vec<usize>), // Indices of energy cards detached
    ToolAttached(GTrainer),     // Tool card attached
    Evolved(GPokemon),          // Pokemon evolved, update all fields at once
}
