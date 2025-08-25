

#[derive(Debug)]
pub struct Card {
    pub name: String,
    pub id: String,
    pub set_code: String,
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
    Trainer(Trainer)
}

#[derive(Debug)]
pub enum Energy {
    Basic(PokemonType),
    Special(SpecialEnergy)
}

#[derive(Debug)]
pub struct SpecialEnergy {

}

#[derive(Debug)]
pub enum PokemonType {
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
pub struct Pokemon {
    r#type: PokemonType, // No standard cards are dual type
    base_hp: u16, // max base hp on a card is 340
    evolves_from: Option<String>, // Card can only evolve from a card whose name exactly matches this string
    weakness: Option<PokemonType>, // SV cards are all x2 weakness
    resistance: Option<PokemonType>, // SV cards are all -30 resistance
    retreat_cost: u8, // All SV cards have colorless retreat cost
    stage: PokemonStage
}

#[derive(Debug)]
pub enum TrainerType {
    Item,
    Tool,
    Supporter,
    Stadium
}

#[derive(Debug)]
pub struct Trainer {
    r#type: TrainerType,
    is_acespec: bool
}