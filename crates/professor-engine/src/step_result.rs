use crate::game_state::GPokemon;
use crate::observation::ObservedGameState;
use professor_core::card::{Card, Energy, StatusFlags, Trainer};

pub enum StepResult<'a> {
    Init(ObservedGameState<'a>),      // Initial game state
    Mulligan(&'a Vec<Vec<&'a Card>>), // Indicates opponent mulliganed and shows each hand that was mulliganed
    Success(Vec<Diff<'a>>),           // Diff'd game state
    Update(Vec<Diff<'a>>), // Simply indicates an update to the game state, usually in response to opponent action
    End(Option<bool>),     // bool indicating if the player won, None indicates draw
    Rejected,              // TODO: Add reason
}

#[derive(Clone, Debug)]
pub enum Diff<'a> {
    None,
    PlayerHand(CardVecDiff<'a>),
    OpponentHand(i8), // Number of cards added or removed from opponent hand
    PlayerBench(BenchDiff<'a>),
    OpponentBench(BenchDiff<'a>),
    PlayerActive(ActiveDiff<'a>),
    OpponentActive(ActiveDiff<'a>),
    PlayerDiscard(CardVecDiff<'a>),
    OpponentDiscard(CardVecDiff<'a>),
    Stadium(Option<&'a Card>),
}
impl<'a> Diff<'a> {
    /// Sanitizes a Diff result to report updates to the other player
    pub fn sanitize(&self) -> Diff<'a> {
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
            // Opponent Diffs explicitly set to none as they should've been reported in
            // unsanitized form to the player whose action caused the initial diff
            Diff::OpponentHand(_)
            | Diff::OpponentBench(_)
            | Diff::OpponentDiscard(_)
            | Diff::OpponentActive(_) => Diff::None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum CardVecDiff<'a> {
    Added(Vec<&'a Card>), // Cards added to vec
    Removed(Vec<usize>),  // Indices of cards removed from vec
}

#[derive(Clone, Debug)]
pub enum ActiveDiff<'a> {
    Added(GPokemon<'a>),
    Retreated,
    Changed(Vec<PokemonDiff<'a>>),
}

#[derive(Clone, Debug)]
pub enum BenchDiff<'a> {
    Added(GPokemon<'a>),
    Removed(usize),
    Changed(usize, Vec<PokemonDiff<'a>>),
}

#[derive(Clone, Debug)]
pub enum PokemonDiff<'a> {
    Health(i8),                             // Add or sub health
    Status(StatusFlags), // Add or remove status, user must XOR with previous flags
    EnergyAttached((&'a Card, &'a Energy)), // Energy card attached
    EnergyDetached(Vec<usize>), // Indices of energy cards detached
    ToolAttached((&'a Card, &'a Trainer)), // Tool card attached
    Evolved(&'a Card),   // Pokemon evolved to this card
}
