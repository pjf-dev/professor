// #[cfg(test)]
// mod tests {
//     use super::*;
// }

use professor_core::card::{Card, SharedString};

pub struct CardDB {
    pub strings: Vec<SharedString>,
    pub cards: Vec<Card>,
}

pub fn pack(_data: CardDB) -> Vec<u8> {
    todo!()
}

pub fn unpack(_raw: Vec<u8>) -> Result<CardDB, ()> {
    todo!()
}
