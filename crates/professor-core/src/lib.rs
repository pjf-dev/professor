mod card;
// pub mod interner;

pub use card::*;

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CardDB {
    pub cards: Vec<Card>,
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
