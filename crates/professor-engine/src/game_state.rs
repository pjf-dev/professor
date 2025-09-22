use professor_core::card::{Card, Energy, StatusFlags, Trainer};

// Todo: Optimize fields (size)
pub struct GPokemon {
    pub base: Card,
    pub attached_energy: Vec<Energy>,
    pub current_hp: u16, // variable hp initialized to base_hp
    pub attached_tool: Option<Trainer>, // Rework Trainer to Trainer(Tool) ??
    pub status_flags: StatusFlags,
    pub evolved: bool, // Stores if the card evolved this turn (cant evolve twice in one turn)
}

// Todo: Optimize fields (size)
pub struct PlayerState {
    // Zones
    pub active_pokemon: Option<GPokemon>,
    pub bench: Vec<GPokemon>, // could be limited to 5 (7 w/ Tera)
    pub prize_cards: Vec<Card>, // 6 prize card max
    pub deck: Vec<Card>, // Max 60 cards
    pub discard: Vec<Card>, // Also max 60 cards
    pub hand: Vec<Card>, // Initializes to 7 cards
    // Actions (reset each turn)
    pub played_energy: bool, // Only one energy from hand per turn
    pub played_supporter: bool, // Only one supporter may be played per turn
    pub played_stadium: bool, // Only one stadium may be played per turn
    pub retreated: bool, // Can only retreat once per turn
}
impl PlayerState {
    pub fn new(deck: [Card; 60]) -> Self {
        Self {
            active_pokemon: None,
            bench: vec![],
            prize_cards: vec![],
            deck: Vec::from(deck), // Deck
            discard: vec![],
            hand: vec![],
            played_energy: false,
            played_supporter: false,
            played_stadium: false,
            retreated: false,
        }
    }
}

pub struct GameState {
    pub p1_state: PlayerState,
    pub p2_state: PlayerState,
    pub stadium: Option<Trainer>, // Stadium card in play
    pub p1_turn: bool, // Indicates p1 turn (true) or p2 turn (false)
}