use crate::card::{Card, CardData};

pub mod card;
pub mod interner;

#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub struct CardDB {
    pub cards: Vec<Card>,
    pub strings: Vec<String>,
    pub card_data: Vec<CardData>,
}

impl CardDB {
    pub fn get_string(&self, id: u32) -> Option<&String> {
        self.strings.get(id as usize)
    }
    pub fn get_card_data(&self, id: u32) -> Option<&CardData> {
        self.card_data.get(id as usize)
    }
}
