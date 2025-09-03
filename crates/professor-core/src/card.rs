#[cfg(feature = "sync")]
pub type SharedString = std::sync::Arc<String>;
#[cfg(not(feature = "sync"))]
pub type SharedString = std::rc::Rc<String>;

#[derive(Debug)]
pub struct Card {
    pub name: SharedString,
    pub set_code: SharedString,
    pub id: u16, // number
    pub data: CardData,
}

impl Card {
    pub fn full_id(&self) -> String {
        format!("{}-{}", self.set_code, self.id)
    }
}

#[derive(Debug)]
pub enum CardData {
    Pokemon(Pokemon),
    Energy(Energy),
    Trainer(Trainer),
}

#[derive(Debug)]
pub enum Energy {
    Basic(EnergyType),
    Special(SpecialEnergy),
}

#[derive(Debug)]
pub struct SpecialEnergy {}

#[derive(Debug)]
pub enum EnergyType {
    Grass,
    Fire,
    Water,
    Electric,
    Psychic,
    Fighting,
    Dark,
    Metal,
    Colorless, // "Normal" type
    Dragon,
    // Fairy // Not legal in Standard
}

#[derive(Debug)]
pub enum PokemonStage {
    Basic,
    Stage1,
    Stage2,
}

#[derive(Debug)]
pub enum PokemonAttribute {
    #[allow(non_camel_case_types)]
    ex, // Different from EX uppercase
    Future,
    Ancient,
    Tera,
}

#[derive(Debug)]
pub struct Pokemon {
    pub r#type: EnergyType,                 // No standard cards are dual type
    pub base_hp: u16,                       // max base hp on a card is 340
    pub evolves_from: Option<SharedString>, // Card can only evolve from a card whose name exactly matches this string
    pub weakness: Option<EnergyType>,       // SV cards are all x2 weakness
    pub resistance: Option<EnergyType>,     // SV cards are all -30 resistance
    pub retreat_cost: u8,                   // All SV cards have colorless retreat cost
    pub stage: PokemonStage,
    pub attributes: Vec<PokemonAttribute>, // Optimize this later
}

#[derive(Debug)]
pub enum TrainerType {
    Item,
    Tool,
    Supporter,
    Stadium,
}

#[derive(Debug)]
pub enum TrainerAttribute {
    Future,
    Ancient,
    Ace, // Ace Spec
}

#[derive(Debug)]
pub struct Trainer {
    pub r#type: TrainerType,
    pub attributes: Vec<TrainerAttribute>,
}
