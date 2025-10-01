use professor_core::card::{Card, CardData, Energy, Pokemon, PokemonStage, StatusFlags, Trainer};
use rand::seq::SliceRandom;

// Todo: Optimize fields (size)
pub struct GPokemon<'a> {
    pub base: &'a Card,
    pub base_pokemon: &'a Pokemon,
    pub attached_energy: Vec<Energy>,
    pub current_hp: u16,                // variable hp initialized to base_hp
    pub attached_tool: Option<Trainer>, // Rework Trainer to Trainer(Tool) ??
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
        self
            .hand
            .iter()
            .enumerate()
            .filter_map(|(i, card)| {
                if let CardData::Pokemon(pokemon) = &card.data
                    && pokemon.stage == PokemonStage::Basic {
                        return Some(i as u8);
                }
                None
            })
            .collect()
    }
}
