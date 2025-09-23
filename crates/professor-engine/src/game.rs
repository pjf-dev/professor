use crate::game_state::{GameState, PlayerState};
use professor_core::CardDB;
use professor_core::card::Card;

pub struct Game<'a> {
    card_db: &'a CardDB,
    pub state: GameState<'a>,
    pub started: bool, // Indicates if game already started by performing initial actions (shuffle, draw, prize, etc)
}

impl<'a> Game<'a> {
    pub fn new(card_db: &'a CardDB, p1_deck: [Card; 60], p2_deck: [Card; 60]) -> Self {
        // TODO: Deck validation
        let p1_state = PlayerState::new(p1_deck);
        let p2_state = PlayerState::new(p2_deck);
        Self {
            card_db,
            state: GameState {
                p1_state,
                p2_state,
                stadium: None,
                p1_turn: true, // Todo: Randomize start (flip coin)
            },
            started: false,
        }
    }

    pub fn start(&mut self) -> bool {
        if self.started {
            // Todo: Throw error
            return false;
        }

        // Initialize game by:
        // - Flip coin to decide who goes first
        // - Shuffle decks
        // - Draw 7 cards (each player)
        // - Check for basic Pokemon, if none, reshuffle and note down for mulligan rule

        self.started = true;
        true
    }
}
