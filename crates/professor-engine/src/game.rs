use professor_core::card::Card;
use crate::game_state::{GameState, PlayerState};

pub struct Game {
    pub state: GameState,
    pub started: bool, // Indicates if game already started by performing initial actions (shuffle, draw, prize, etc)
}

impl Game {
    pub fn new(p1_deck: [Card; 60], p2_deck: [Card; 60]) -> Self {
        // TODO: Deck validation
        let p1_state = PlayerState::new(p1_deck);
        let p2_state = PlayerState::new(p2_deck);
        Self {
            state: GameState {
                p1_state,
                p2_state,
                stadium: None,
                p1_turn: true // Todo: Randomize start (flip coin)
            },
            started: false,
        }
    }
}