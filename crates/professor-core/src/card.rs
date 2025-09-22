use bitflags::bitflags;
use crate::interner::InternId;

#[derive(Debug)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub struct Card {
    pub name: InternId,
    pub set_code: InternId,
    pub id: u16, // number
    pub data: InternId,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub enum CardData {
    Pokemon(Pokemon),
    Energy(Energy),
    Trainer(Trainer),
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub enum Energy {
    Basic(EnergyType),
    Special(SpecialEnergy),
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub struct SpecialEnergy {}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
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

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub enum PokemonStage {
    Basic,
    Stage1,
    Stage2,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub enum PokemonAttribute {
    #[allow(non_camel_case_types)]
    ex, // Different from EX uppercase
    Future,
    Ancient,
    Tera,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub struct Pokemon {
    pub r#type: EnergyType,             // No standard cards are dual type
    pub base_hp: u16,                   // max base hp on a card is 340
    pub evolves_from: Option<InternId>, // Card can only evolve from a card whose name exactly matches this string
    pub weakness: Option<EnergyType>,   // SV cards are all x2 weakness
    pub resistance: Option<EnergyType>, // SV cards are all -30 resistance
    pub retreat_cost: u8,               // All SV cards have colorless retreat cost
    pub stage: PokemonStage,
    pub attributes: Vec<PokemonAttribute>, // Optimize this later
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub enum TrainerType {
    Item,
    Tool,
    Supporter,
    Stadium,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub enum TrainerAttribute {
    Future,
    Ancient,
    Ace, // Ace Spec
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
pub struct Trainer {
    pub r#type: TrainerType,
    pub attributes: Vec<TrainerAttribute>,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize)
)]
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