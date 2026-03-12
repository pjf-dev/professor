use std::fmt::Formatter;
use std::num::ParseIntError;
use serde::de::{Error, Visitor};
use crate::types::CardID;

pub struct CardIDVisitor;

impl<'de> Visitor<'de> for CardIDVisitor {
    type Value = CardID;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        formatter.write_str("a card ID in the format {set_code}-{id}")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        v.split_once('-')
            .ok_or(E::custom("Invalid card ID format"))
            .and_then(|(set_code, id)| id.parse::<u16>()
                .map(|id| CardID::new(set_code, id))
                .map_err(|_| E::custom("Invalid card ID number"))
            )
    }

    fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        self.visit_str(v)
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: Error,
    {
        self.visit_str(&v)
    }
}