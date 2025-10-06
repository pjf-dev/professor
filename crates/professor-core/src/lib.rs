use crate::card::Card;

pub mod card;
// pub mod interner;

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CardDB {
    pub cards: Vec<Card>,
}
