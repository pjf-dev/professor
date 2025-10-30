use crate::{CardVecDiff, Diff, PokemonDiff};
use professor_core::{
    CardData, Energy, PlayerID, Pokemon, PokemonStage, SharedCard, StatusFlags, Trainer,
};
use rand::seq::SliceRandom;

pub trait GCard: Sized {
    type BaseType;
    fn new(base: SharedCard) -> Option<Self>;
    fn base(&self) -> &SharedCard;
    fn base_typed(&self) -> &Self::BaseType;
}

#[derive(Debug, Clone)]
pub struct GEnergy {
    base: SharedCard,
}
impl GCard for GEnergy {
    type BaseType = Energy;
    fn new(base: SharedCard) -> Option<Self> {
        match &base.data {
            CardData::Energy(_) => Some(GEnergy { base }),
            _ => None,
        }
    }
    fn base(&self) -> &SharedCard {
        &self.base
    }
    fn base_typed(&self) -> &Self::BaseType {
        match &self.base.data {
            CardData::Energy(base_energy) => base_energy,
            _ => panic!("GEnergy base card should always be of type Energy"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct GTrainer {
    base: SharedCard,
}
impl GCard for GTrainer {
    type BaseType = Trainer;
    fn new(base: SharedCard) -> Option<Self> {
        match &base.data {
            CardData::Trainer(_) => Some(GTrainer { base }),
            _ => None,
        }
    }
    fn base(&self) -> &SharedCard {
        &self.base
    }
    fn base_typed(&self) -> &Self::BaseType {
        match &self.base.data {
            CardData::Trainer(base_trainer) => base_trainer,
            _ => panic!("GTrainer base card should always be of type Trainer"),
        }
    }
}

// Todo: Optimize fields (size)
#[derive(Debug, Clone)]
pub struct GPokemon {
    base: SharedCard,
    pub attached_energy: Vec<GEnergy>, // Reference to energy Card and quick access to data
    pub current_hp: u16,               // variable hp initialized to base_hp
    pub attached_tool: Option<GTrainer>, // Reference to tool card in CardDB and quick access to trainer data
    pub status_flags: StatusFlags,
    pub evolved: bool, // Stores if the card evolved this turn (can't evolve twice in one turn)
    pub evolution_chain: Vec<SharedCard>,
}
impl GCard for GPokemon {
    type BaseType = Pokemon;
    fn new(base: SharedCard) -> Option<Self> {
        match &base.data {
            CardData::Pokemon(base_pokemon) => Some(Self {
                attached_energy: Vec::new(),
                current_hp: base_pokemon.base_hp,
                attached_tool: None,
                status_flags: StatusFlags::None,
                evolved: true, // Pokémon cannot evolve on first turn in play
                base,
                evolution_chain: Vec::new(),
            }),
            _ => None, // Todo: Throw error
        }
    }
    fn base(&self) -> &SharedCard {
        &self.base
    }
    fn base_typed(&self) -> &Self::BaseType {
        match &self.base.data {
            CardData::Pokemon(base_pokemon) => base_pokemon,
            _ => panic!("GPokemon base card should always be of type Pokémon"),
        }
    }
}
impl GPokemon {
    pub fn evolve(&mut self, new_base: SharedCard) -> Option<PokemonDiff> {
        match new_base.data {
            CardData::Pokemon(_) => {
                let evolved_from = std::mem::replace(&mut self.base, new_base);
                self.evolution_chain.push(evolved_from);
                self.current_hp = self.base_typed().base_hp;
                self.status_flags = StatusFlags::None; // Evolution clears status
                self.evolved = true;
                Some(PokemonDiff::Evolved(self.clone()))
            }
            _ => None,
        }
    }
}

// Todo: Optimize fields (size)
pub struct PlayerState {
    // Zones
    pub active_pokemon: Option<GPokemon>,
    pub bench: Vec<Option<GPokemon>>, // could be limited to 5 (7 w/ Tera)
    pub prize_cards: Vec<Option<SharedCard>>, // 6 prize card max
    pub deck: Vec<SharedCard>,        // Max 60 cards
    pub discard: Vec<SharedCard>,     // Also max 60 cards
    pub hand: Vec<SharedCard>,        // Initializes to 7 cards
    // Actions (reset each turn)
    pub played_energy: bool,    // Only one energy from hand per turn
    pub played_supporter: bool, // Only one supporter may be played per turn
    pub played_stadium: bool,   // Only one stadium may be played per turn
    pub retreated: bool,        // Can only retreat once per turn
}
impl PlayerState {
    pub fn new(deck: [SharedCard; 60]) -> Self {
        Self {
            active_pokemon: None,
            bench: std::iter::repeat_n(None, 5).collect(), // Max 5 without Tera
            prize_cards: std::iter::repeat_n(None, 6).collect(), // Standard play has 6 prize cards
            deck: Vec::from(deck),
            discard: vec![],
            hand: Vec::with_capacity(7), // Initial had has 7 cards
            played_energy: false,
            played_supporter: false,
            played_stadium: false,
            retreated: false,
        }
    }

    pub fn draw(&mut self, count: u8) -> Diff {
        let cards: Vec<SharedCard> = self.deck.drain(0..count as usize).collect();
        self.hand.extend(cards.clone());
        Diff::PlayerHand(CardVecDiff::Added(cards))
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
    pub fn init_draw_and_check(
        &mut self,
        rng: &mut impl rand::Rng,
    ) -> (Diff, Vec<Vec<SharedCard>>) {
        let mut mulligans: Vec<Vec<SharedCard>> = Vec::new();
        loop {
            self.shuffle(rng);
            // Draw 7 cards
            let hand_diff = self.draw(7);
            // Check if hand has basic Pokemon
            if !self.find_basic_pokemon_in_hand().is_empty() {
                // No mulligan in hand
                return (hand_diff, mulligans);
            } else {
                let mulligan = self.hand.clone(); // Cloning a vec of references
                // Move cards back to deck for reshuffle
                self.deck.extend(self.hand.drain(0..7));
                mulligans.push(mulligan);
            }
        }
    }

    pub fn bench_full(&self) -> bool {
        self.bench.iter().all(|x| x.is_some())
    }

    pub fn available_bench_slots(&self) -> Vec<u8> {
        self.bench
            .iter()
            .enumerate()
            .filter_map(|(i, x)| if x.is_none() { Some(i as u8) } else { None })
            .collect()
    }
}

pub struct GameState {
    pub player_state: [PlayerState; 2],
    pub stadium: Option<SharedCard>, // Stadium card in play
    pub turn: PlayerID,              // Indicates p1 turn (false, 0) or p2 turn (true, 1)
    pub started: bool, // Indicates if game already started by performing initial actions (shuffle, draw, prize, etc)
    pub ended: bool,
}
impl GameState {
    pub fn new(p1_state: PlayerState, p2_state: PlayerState) -> Self {
        Self {
            player_state: [p1_state, p2_state],
            stadium: None,
            turn: PlayerID::P1, // Randomized in game setup() function
            started: false,
            ended: false,
        }
    }

    // pub(crate) fn observe(&'a self, pid: PlayerID) -> ObservedGameState<'a> {
    //     let pid = pid as usize;
    //     let opp = pid ^ 1; // 0 -> 1, 1 -> 0
    //     let player_state = &self.player_state[pid];
    //     let opponent_state = &self.player_state[opp];
    //     ObservedGameState {
    //         player_active: player_state.active_pokemon.as_ref(),
    //         opponent_active: opponent_state.active_pokemon.as_ref(),
    //         player_bench: &player_state.bench,
    //         opponent_bench: &opponent_state.bench,
    //         player_hand: &player_state.hand,
    //         opponent_hand_count: opponent_state.hand.len() as u8, // hand len should never exceed 60 in theory
    //         player_discard: &player_state.discard,
    //         opponent_discard: &opponent_state.discard,
    //         stadium: self.stadium,
    //         played_energy: player_state.played_energy,
    //         played_supporter: player_state.played_supporter,
    //         played_stadium: player_state.played_stadium,
    //         retreated: player_state.retreated,
    //     }
    // }
}
