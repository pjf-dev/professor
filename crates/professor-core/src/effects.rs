// Structs for game effects like attacks, abilities, and trainers

use crate::EnergyType;

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Effect {
    timing: EffectTiming,
    condition: EffectCondition,
    cost: EffectCost,
    target: EffectTarget,
    body: Vec<EffectAction>,
}

/// Represents when the effect should be examined for execution
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectTiming {
    Immediate, // Immediately execute the effect
}

/// Represents the condition that must be satisfied for the effect to take place
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectCondition {
    None, // No condition, always execute
}

/// Represents the cost required to enact the effect
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectCost {
    None, // No cost
}

/// Specifies the target of an effect
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectTarget {
    Player(PlayerTarget),
    Pokemon(PokemonTarget),
}
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PlayerTarget {
    PlayerSelf,
    /// The person who activated the ability
    Opponent,
    /// opponent to PlayerSelf
    Both,
}
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PokemonTarget {
    Single(PokemonTargetSpec),
    Any(Vec<PokemonTargetSpec>),      // single choice with many
    Many(u8, Vec<PokemonTargetSpec>), // quantity, target spec
}
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum PokemonTargetSpec {
    PokemonSelf, // The card that caused the action
    PlayerActive,
    OpponentActive,
    PlayerBench, // any bench
    OpponentBench,
}
#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum EffectAction {
    Draw(u8),
    RecoverConditions,
    Damage(u16),
    DiscardHand,
}

#[derive(Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Attack {
    energy_requirement: Vec<EnergyType>,
    effects: Vec<Effect>,
}
