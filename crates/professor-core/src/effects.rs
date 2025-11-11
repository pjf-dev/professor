// Structs for game effects like attacks, abilities, and trainers

pub struct Effect {
    timing: EffectTiming,
    condition: EffectCondition,
    cost: EffectCost,
    target: EffectTarget,
    body: Vec<EffectAction>,
}

/// Represents when the effect should be examined for execution
pub enum EffectTiming {
    Immediate, // Immediately execute the effect
}

/// Represents the condition that must be satisfied for the effect to take place
pub enum EffectCondition {
    None, // No condition, always execute
}

/// Represents the cost required to enact the effect
pub enum EffectCost {
    None, // No cost
}

/// Specifies the target of an effect
pub enum EffectTarget {
    Player(PlayerTarget),
    Pokemon(PokemonTarget),
}
pub enum PlayerTarget {
    PlayerSelf,
    /// The person who activated the ability
    Opponent,
    /// opponent to PlayerSelf
    Both,
}
pub enum PokemonTarget {
    PokemonSelf, // The card that caused the action
    PlayerActive,
    OpponentActive,
    PlayerBench, // any bench
    OpponentBench,
    Any(u8, Vec<PokemonTarget>), // quantity, target spec
}

pub enum EffectAction {
    Draw(u8),
    RecoverConditions,
    Damage(u16),
    DiscardHand,
}
