use crate::game_state::GPokemon;
use professor_core::card::Card;

/// Game state that is observable by player agents
pub struct ObservableGameState<'a> {
    pub player_active: Option<&'a GPokemon<'a>>,
    pub opponent_active: Option<&'a GPokemon<'a>>,
    pub player_bench: &'a Vec<GPokemon<'a>>,
    pub opponent_bench: &'a Vec<GPokemon<'a>>,
    pub player_hand: &'a Vec<&'a Card>,
    pub opponent_hand_count: u8, // Can only see num cards opponent has
    pub player_discard: &'a Vec<&'a Card>,
    pub opponent_discard: &'a Vec<&'a Card>,
    pub stadium: Option<&'a Card>,
    pub played_energy: bool,
    pub played_supporter: bool,
    pub played_stadium: bool,
    pub retreated: bool,
}
