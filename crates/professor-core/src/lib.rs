mod card;
// pub mod interner;

pub use card::*;
use std::collections::HashMap;

#[derive(Debug, Eq, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CardDB {
    cards: Vec<Card>,
    full_id_index: HashMap<CardID, usize>,
}

impl CardDB {
    pub fn new(cards: Vec<Card>) -> CardDB {
        // Build indexes
        let mut full_id_index = HashMap::with_capacity(cards.len());
        for (i, card) in cards.iter().enumerate() {
            full_id_index.insert(card.id.clone(), i);
        }
        CardDB {
            cards,
            full_id_index,
        }
    }

    pub fn find_by_id(&self, id: &CardID) -> Option<&Card> {
        self.full_id_index.get(id).map(|&i| &self.cards[i])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerID {
    P1 = 0,
    P2 = 1,
}
impl PlayerID {
    pub fn from_u8(n: u8) -> Option<Self> {
        match n {
            0 => Some(PlayerID::P1),
            1 => Some(PlayerID::P2),
            _ => None,
        }
    }
    /// Invert player ID
    /// P1 -> P2
    /// P2 -> P1
    pub fn invert(&self) -> PlayerID {
        match self {
            PlayerID::P1 => PlayerID::P2,
            PlayerID::P2 => PlayerID::P1,
        }
    }
}
