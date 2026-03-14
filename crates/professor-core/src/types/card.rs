use crate::types::{Ability, Attack, Effect};
use bitflags::bitflags;
#[cfg(feature = "parser")]
use {
    crate::parser::serde::*,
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

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Card {
    pub name: String,
    pub id: CardID,
    pub img_url: String,
    pub data: CardData,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize), serde(tag = "supertype"))]
pub enum CardData {
    #[cfg_attr(feature = "parser", serde(rename = "Pokémon"))]
    Pokemon(Pokemon),
    Energy(Energy),
    Trainer(Trainer),
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize), serde(tag = "subtype"))]
pub enum Energy {
    #[cfg_attr(feature = "parser", serde(deserialize_with = "deserialize_basic_energy"))]
    Basic(EnergyType),
    Special(SpecialEnergy),
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct SpecialEnergy {
    pub effects: Vec<Effect>,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize))]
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
#[cfg_attr(feature = "parser", derive(serde::Deserialize))]
pub enum PokemonStage {
    Basic,
    #[cfg_attr(feature = "parser", serde(rename = "Stage 1"))]
    Stage1,
    #[cfg_attr(feature = "parser", serde(rename = "Stage 2"))]
    Stage2,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize))]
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
    pub abilities: Vec<Ability>, // Possibly empty list of abilities
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize))]
pub enum TrainerType {
    Item,
    #[cfg_attr(feature = "parser", serde(rename = "Pokémon Tool"))]
    Tool,
    Supporter,
    Stadium,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize))]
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
