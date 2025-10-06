use crate::game::PlayerID;
use crate::observation::ObservedGameState;
use professor_core::card::{Card, CardData, Energy, Pokemon, PokemonStage, StatusFlags, Trainer};
use rand::seq::SliceRandom;

// Todo: Optimize fields (size)
#[derive(Debug, Clone)]
pub struct GPokemon<'a> {
    pub base: &'a Card,
    pub base_pokemon: &'a Pokemon, // Provides quick access to underlying pokemon data
    pub attached_energy: Vec<(&'a Card, &'a Energy)>, // Reference to energy Card and quick access to data
    pub current_hp: u16,                              // variable hp initialized to base_hp
    pub attached_tool: Option<(&'a Card, &'a Trainer)>, // Reference to tool card in CardDB and quick access to trainer data
    pub status_flags: StatusFlags,
    pub evolved: bool, // Stores if the card evolved this turn (can't evolve twice in one turn)
}
impl<'a> GPokemon<'a> {
    pub fn new(base: &'a Card) -> Option<Self> {
        match &base.data {
            CardData::Pokemon(base_pokemon) => Some(Self {
                base,
                base_pokemon,
                attached_energy: Vec::new(),
                current_hp: base_pokemon.base_hp,
                attached_tool: None,
                status_flags: StatusFlags::None,
                evolved: false,
            }),
            _ => None, // Todo: Throw error
        }
    }
}

// Todo: Optimize fields (size)
pub struct PlayerState<'a> {
    // Zones | Todo: Optimize vec sizes
    pub active_pokemon: Option<GPokemon<'a>>,
    pub bench: Vec<GPokemon<'a>>,   // could be limited to 5 (7 w/ Tera)
    pub prize_cards: Vec<&'a Card>, // 6 prize card max
    pub deck: Vec<&'a Card>,        // Max 60 cards
    pub discard: Vec<&'a Card>,     // Also max 60 cards
    pub hand: Vec<&'a Card>,        // Initializes to 7 cards
    // Actions (reset each turn)
    pub played_energy: bool,    // Only one energy from hand per turn
    pub played_supporter: bool, // Only one supporter may be played per turn
    pub played_stadium: bool,   // Only one stadium may be played per turn
    pub retreated: bool,        // Can only retreat once per turn
}
impl<'a> PlayerState<'a> {
    pub fn new(deck: [&'a Card; 60]) -> Self {
        Self {
            active_pokemon: None,
            bench: Vec::with_capacity(5),       // Max 5 without Tera
            prize_cards: Vec::with_capacity(6), // Standard play has 6 prize cards
            deck: Vec::from(deck),
            discard: vec![],
            hand: Vec::with_capacity(7), // Initial had has 7 cards
            played_energy: false,
            played_supporter: false,
            played_stadium: false,
            retreated: false,
        }
    }

    pub fn draw(&mut self, count: u8) {
        self.hand.extend(self.deck.drain(0..count as usize));
    }

    pub fn shuffle(&mut self, rng: &mut impl rand::Rng) {
        // Shuffle deck in place
        // Uses algo based on Durstenfeld's algorithm,
        // which itself is based on Fisher-Yates shuffle
        self.deck.shuffle(rng)
    }

    pub fn find_basic_pokemon_in_hand(&self) -> Vec<u8> {
        self.hand
            .iter()
            .enumerate()
            .filter_map(|(i, card)| {
                if let CardData::Pokemon(pokemon) = &card.data
                    && pokemon.stage == PokemonStage::Basic
                {
                    return Some(i as u8);
                }
                None
            })
            .collect()
    }

    /// Reset per-turn action flags
    pub fn reset_turn_flags(&mut self) {
        self.played_energy = false;
        self.played_supporter = false;
        self.played_stadium = false;
        self.retreated = false;
    }

    /// Performs initial draw and checks for basic Pokemon in hand
    /// noting down each hand for which a mulligan occurred
    pub fn init_draw_and_check(&mut self, rng: &mut impl rand::Rng) -> Vec<Vec<&'a Card>> {
        let mut mulligans: Vec<Vec<&'a Card>> = Vec::new();
        loop {
            self.shuffle(rng);
            // Draw 7 cards
            self.draw(7);
            // Check if hand has basic Pokemon
            if !self.find_basic_pokemon_in_hand().is_empty() {
                // No mulligan in hand
                break;
            } else {
                let mulligan = self.hand.clone(); // Cloning a vec of references
                // Move cards back to deck for reshuffle
                self.deck.extend(self.hand.drain(0..7));
                mulligans.push(mulligan);
            }
        }
        mulligans
    }
}

pub struct GameState<'a> {
    pub player_state: [PlayerState<'a>; 2],
    pub stadium: Option<&'a Card>, // Stadium card in play
    pub turn: PlayerID,            // Indicates p1 turn (false, 0) or p2 turn (true, 1)
    pub started: bool, // Indicates if game already started by performing initial actions (shuffle, draw, prize, etc)
    pub ended: bool,
}
impl<'a> GameState<'a> {
    pub fn new(p1_state: PlayerState<'a>, p2_state: PlayerState<'a>) -> Self {
        Self {
            player_state: [p1_state, p2_state],
            stadium: None,
            turn: PlayerID::P1, // Randomized in game setup() function
            started: false,
            ended: false,
        }
    }

    pub(crate) fn observe(&'a self, pid: PlayerID) -> ObservedGameState<'a> {
        let pid = pid as usize;
        let opp = pid ^ 1; // 0 -> 1, 1 -> 0
        let player_state = &self.player_state[pid];
        let opponent_state = &self.player_state[opp];
        ObservedGameState {
            player_active: player_state.active_pokemon.as_ref(),
            opponent_active: opponent_state.active_pokemon.as_ref(),
            player_bench: &player_state.bench,
            opponent_bench: &opponent_state.bench,
            player_hand: &player_state.hand,
            opponent_hand_count: opponent_state.hand.len() as u8, // hand len should never exceed 60 in theory
            player_discard: &player_state.discard,
            opponent_discard: &opponent_state.discard,
            stadium: self.stadium,
            played_energy: player_state.played_energy,
            played_supporter: player_state.played_supporter,
            played_stadium: player_state.played_stadium,
            retreated: player_state.retreated,
        }
    }
}
