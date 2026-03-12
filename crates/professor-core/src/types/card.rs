use crate::types::{Attack, Effect};
use bitflags::bitflags;
#[cfg(feature = "parser")]
use {
    crate::parser::serde::CardIDVisitor,
    serde::{Deserialize, Deserializer},
    serde::de::Error,
    serde_json::{Map}
};

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CardID {
    pub set: String,
    pub number: u16,
}

impl CardID {
    pub fn new(set: &str, number: u16) -> Self {
        Self {
            set: set.into(),
            number,
        }
    }
}

#[cfg(feature = "parser")]
impl<'de> Deserialize<'de> for CardID {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        deserializer.deserialize_str(CardIDVisitor)
    }
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize))]
pub struct Card {
    pub name: String,
    pub id: CardID,
    pub img_url: String,
    #[cfg_attr(feature = "parser", serde(flatten))]
    pub data: CardData,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize), serde(tag = "supertype"))]
pub enum CardData {
    #[cfg_attr(feature = "parser", serde(alias = "Pokémon"))]
    Pokemon(Pokemon),
    Energy(Energy),
    Trainer(Trainer),
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
// #[cfg_attr(feature = "parser", derive(serde::Deserialize))]
pub enum Energy {
    Basic(EnergyType),
    Special(SpecialEnergy),
}
impl<'de> Deserialize<'de> for Energy {

    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        let map = Map::deserialize(deserializer)?;
        let subtypes = map.get("subtypes")
            .ok_or(D::Error::missing_field("subtypes"))?.clone();
        let subtypes: Vec<String> = serde_json::from_value(subtypes)?;
        let subtype = subtypes.first().ok_or(D::Error::invalid_length(0, "array of at least length 1"))?;
        match subtype.as_str() {
            "Basic" => Ok(),
            "Special" => Ok(),
        }

    }
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct SpecialEnergy {
    pub effects: Vec<Effect>,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EnergyType {
    Grass,
    Fire,
    Water,
    Lightning,
    Psychic,
    Fighting,
    Darkness,
    Metal,
    Colorless, // "Normal" type
    Dragon,
    // Fairy // Not legal in Standard
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PokemonStage {
    Basic,
    Stage1,
    Stage2,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PokemonAttribute {
    #[allow(non_camel_case_types)]
    ex, // Different from EX uppercase
    Future,
    Ancient,
    Tera,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Pokemon {
    pub r#type: EnergyType,             // No standard cards are dual type
    pub base_hp: u16,                   // max base hp on a card is 340
    pub evolves_from: Option<String>, // Card can only evolve from a card whose name exactly matches this string
    pub weakness: Option<EnergyType>, // SV cards are all x2 weakness
    pub resistance: Option<EnergyType>, // SV cards are all -30 resistance
    pub retreat_cost: u8,             // All SV cards have colorless retreat cost
    pub stage: PokemonStage,
    pub attributes: Vec<PokemonAttribute>, // Optimize this later
    pub attacks: Vec<Attack>,
    pub ability: Option<Vec<Effect>>,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum TrainerType {
    Item,
    Tool,
    Supporter,
    Stadium,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum TrainerAttribute {
    Future,
    Ancient,
    Ace, // Ace Spec
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Trainer {
    pub r#type: TrainerType,
    pub attributes: Vec<TrainerAttribute>,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Eq, PartialEq, Hash, Copy, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct StatusFlags(u8); // Special conditions
bitflags! {
    // Resolved in order of declaration
    impl StatusFlags: u8 {
        const None = 0;
        const Poisoned = 0b_0001;
        const Burned = 0b_0010;
        const Asleep = 0b_0100;
        const Paralyzed = 0b_1000;
        const Confused = 0b_0001_0000;
    }
}
