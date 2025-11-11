mod card;
mod effects;
// pub mod interner;

pub use card::*;
pub use effects::*;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};

#[cfg(not(feature = "multi-thread"))]
pub type SharedCard = std::rc::Rc<Card>;
#[cfg(feature = "multi-thread")]
pub type SharedCard = std::sync::Arc<Card>;

#[derive(Debug, Eq, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CardDB {
    cards: Vec<SharedCard>,
    full_id_index: HashMap<CardID, usize>,
}

impl CardDB {
    pub fn new(cards: Vec<Card>) -> CardDB {
        // Build indexes
        let mut full_id_index = HashMap::with_capacity(cards.len());
        for (i, card) in cards.iter().enumerate() {
            full_id_index.insert(card.id.clone(), i);
        }
        let cards = cards.into_iter().map(SharedCard::new).collect();
        CardDB {
            cards,
            full_id_index,
        }
    }

    pub fn find_by_id(&self, id: &CardID) -> Option<SharedCard> {
        self.full_id_index
            .get(id)
            .map(|i| SharedCard::clone(&self.cards[*i]))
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

impl Display for PlayerID {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayerID::P1 => write!(f, "Player 1"),
            PlayerID::P2 => write!(f, "Player 2"),
        }
    }
}
