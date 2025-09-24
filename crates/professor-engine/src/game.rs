use crate::game_state::PlayerState;
use professor_core::CardDB;
use professor_core::card::{Card, CardData, PokemonStage, Trainer};
use rand::rngs::SmallRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

pub enum Action {
    Draw(u8), // Draw n cards
    Prize(Vec<u8>), // Index of prize cards to take
    Pass, // End turn
}

pub enum StepResult {
    Success,
    Rejected, // TODO: Add reason
    NeedsChoice(ChoiceSpec),
}

pub enum ChoiceSpec {
    Draw(u8), // Draw up to n cards
    Prize(u8), // Take n prize cards
    Pass, // Pass turn
}

pub struct Game<'a> {
    card_db: &'a CardDB,
    rng: SmallRng,
    pub p1_state: PlayerState<'a>,
    pub p2_state: PlayerState<'a>,
    pub stadium: Option<Trainer>, // Stadium card in play
    pub p1_turn: bool,            // Indicates p1 turn (true) or p2 turn (false)
    pub started: bool, // Indicates if game already started by performing initial actions (shuffle, draw, prize, etc)
}

impl<'a> Game<'a> {
    pub fn new(card_db: &'a CardDB, p1_deck: [Card; 60], p2_deck: [Card; 60]) -> Self {
        // TODO: Deck validation
        let p1_state = PlayerState::new(p1_deck);
        let p2_state = PlayerState::new(p2_deck);
        Self {
            card_db,
            rng: SmallRng::from_os_rng(),
            p1_state,
            p2_state,
            stadium: None,
            p1_turn: true, // Randomized in start() function
            started: false,
        }
    }

    // Initialize game by:
    // - Flip coin to decide who goes first
    // - Shuffle decks
    // - Draw 7 cards (each player)
    // - Check for basic Pokemon, if none, reshuffle and note down for mulligan rule
    pub fn start(&mut self) -> bool {
        if self.started {
            // Todo: Throw error
            return false;
        }

        // "Flip coin" deciding first player
        self.p1_turn = self.rng.random();
        // Initially shuffle and draw cards for both players, noting mulligans | todo: mulligan handling
        let p1_mulligans = init_draw_and_check(&mut self.p1_state, &mut self.rng);
        let p2_mulligans = init_draw_and_check(&mut self.p2_state, &mut self.rng);

        self.started = true;
        true
    }

    // Game step function to be called by library consumers to advance the game
    pub fn step(&mut self, action: Action) -> Result<StepResult, ()>{
        todo!()
    }
}

fn init_draw_and_check(pstate: &mut PlayerState, rng: &mut SmallRng) -> u8 {
    let mut mulligans: u8 = 0;
    loop {
        // Shuffle deck in place
        // Uses algo based on Durstenfeld's algorithm,
        // which itself is based on Fisher-Yates shuffle
        pstate.deck.shuffle(rng);
        // Move first 7 cards to hand
        pstate.hand.extend(pstate.deck.drain(0..7));
        // Check if hand has basic Pokemon
        if pstate
            .hand
            .iter()
            .find(|&card| {
                if let CardData::Pokemon(pokemon) = &card.data {
                    pokemon.stage == PokemonStage::Basic
                } else {
                    false
                }
            })
            .is_some()
        {
            // No mulligan in hand
            break;
        } else {
            mulligans += 1;
        }
    }
    mulligans
}
