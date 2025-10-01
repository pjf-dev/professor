use crate::game::PlayerID;
use crate::game_state::GPokemon;
use crate::observation::ObservableGameState;
use professor_core::card::{Card, StatusFlags};

pub enum StepResult<'a> {
    Init(ObservableGameState<'a>),    // Initial game state
    Mulligan(&'a Vec<Vec<&'a Card>>), // Indicates opponent mulliganed and shows each hand that was mulliganed
    Success(Diff<'a>),                // Diff'd game state
    End(Option<PlayerID>),            // Player who won the game, None indicates draw
    Rejected,                         // TODO: Add reason
}

pub enum Diff<'a> {
    None,
    PlayerHand(CardVecDiff<'a>),
    OpponentHand(i8), // Number of cards added or removed from opponent hand
    PlayerBench(PokemonVecDiff<'a>),
    OpponentBench(PokemonVecDiff<'a>),
    PlayerActive(PokemonDiff),
    OpponentActive(Option<GPokemon<'a>>),
    PlayerDiscard(CardVecDiff<'a>),
    OpponentDiscard(CardVecDiff<'a>),
    Stadium(Option<Card>),
    PlayedEnergy(bool),
    PlayedSupporter(bool),
    PlayedStadium(bool),
    Retreated(bool),
}

pub enum CardVecDiff<'a> {
    Added(Vec<&'a Card>), // Cards added to vec
    Removed(Vec<usize>),  // Indices of cards removed from vec
}

pub enum PokemonVecDiff<'a> {
    Added(Vec<&'a GPokemon<'a>>),
    Removed(Vec<usize>),
    Changed(Vec<(usize, GPokemon<'a>)>),
}

// TODO: More diffs
pub enum PokemonDiff {
    Health(i8),          // Add or sub health
    Status(StatusFlags), // Add or remove status, user must XOR with previous flags
}
