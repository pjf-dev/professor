use crate::card::Card;

pub mod card;
pub mod interner;

#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CardDB {
    pub cards: Vec<Card>,
}
