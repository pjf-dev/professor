// Structs for game effects like attacks, abilities, and trainers

use crate::types::{EnergyType, PokemonAttribute, PokemonStage, StatusFlags, TrainerType};

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Effect {
    pub timing: EffectTiming,
    pub condition: EffectCondition,
    pub cost: EffectCost,
    pub target: EffectTarget,
    pub body: Vec<EffectAction>,
}

/// Represents when the effect should be examined for execution
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectTiming {
    Immediate, // Immediately execute the effect
}

/// Represents the condition that must be satisfied for the effect to take place
#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectCondition {
    None,                                 // No condition, always execute
    DiscardFromHand(u8, Vec<CardTarget>), // quantity, valid card targets
}

/// Represents the cost required to enact the effect
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectCost {
    None, // No cost
}

/// Specifies the target of an effect
#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectTarget {
    Player(PlayerTarget),
    Pokemon(PokemonEffectTarget),
}
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PlayerTarget {
    PlayerSelf,
    /// The person who activated the ability
    Opponent,
    /// opponent to PlayerSelf
    Both,
}
#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PokemonEffectTarget {
    Single(PokemonTargetSpec),
    Any(Vec<PokemonTargetSpec>),      // single choice with many
    Many(u8, Vec<PokemonTargetSpec>), // quantity, target spec
}
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PokemonTargetSpec {
    PokemonSelf, // The card that caused the action
    PlayerActive,
    OpponentActive,
    PlayerBench, // any bench
    OpponentBench,
}
#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectAction {
    Draw(u8),
    RecoverConditions,
    ApplyConditions(StatusFlags),
    Damage(u16),
    DiscardHand,
    SearchDeck(Vec<CardTarget>, SearchPlacement, u8), // valid cards, card placement, quantity
    ShuffleDeck,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum CardTarget {
    Pokemon(PokemonCardTarget),
    Energy(EnergyCardTarget),
    Trainer(Option<TrainerType>),
    Any,
}
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PokemonCardTarget {
    Stage(PokemonStage),
    Attribute(PokemonAttribute),
    Any,
}
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EnergyCardTarget {
    Basic(Option<EnergyType>),
    Special,
    Any,
}
/// Where the card goes after searching
#[derive(Debug, Eq, PartialEq, Hash, Clone, Copy)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum SearchPlacement {
    Pokemon(PokemonTargetSpec),
    Hand,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Attack {
    pub energy_requirement: Vec<EnergyType>,
    pub base_damage: u16, // Can be 0
    pub effects: Vec<Effect>,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "parser", derive(serde::Deserialize))]
pub enum AbilityType {
    Ability,
}

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Ability {
    pub ability_type: AbilityType,
    pub effects: Vec<Effect>,
}