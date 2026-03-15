use std::cell::LazyCell;
use regex::Regex;
use crate::types::{CardTarget, Effect, EffectAction, EffectCondition, EffectCost, EffectTarget, EffectTiming, EnergyCardTarget, PlayerTarget, PokemonCardTarget, PokemonEffectTarget, PokemonStage, PokemonTargetSpec, SearchPlacement, StatusFlags};

// Parse effects fn carried over from professor-data
// to allow moving all parsing to professor-core without
// feature loss before the new text parser is complete
pub(super) fn parse_effects(text: &str) -> Vec<Effect> {
    const DISCARD_DRAW_REGEX: LazyCell<Regex> =
        LazyCell::new(|| Regex::new(r"^Discard your hand and draw ([1-9]) cards\.$").unwrap());
    const DRAW_REGEX: LazyCell<Regex> =
        LazyCell::new(|| Regex::new(r"^Draw ([1-9]) cards\.$").unwrap());
    const SIMPLE_STATUS_REGEX: LazyCell<Regex> = LazyCell::new(|| {
        Regex::new(r"^(This|Your opponent's Active) Pokémon is now (Asleep|Poisoned|Burned|Confused|Paralyzed)\.$").unwrap()
    });

    fn parse_status(status_str: &str) -> Option<StatusFlags> {
        let status = match status_str.to_lowercase().as_str() {
            "asleep" => StatusFlags::Asleep,
            "poisoned" => StatusFlags::Poisoned,
            "burned" => StatusFlags::Burned,
            "confused" => StatusFlags::Confused,
            "paralyzed" => StatusFlags::Paralyzed,
            _ => StatusFlags::None,
        };
        if status != StatusFlags::None {
            Some(status)
        } else {
            None
        }
    }

    let mut effects: Vec<Effect> = Vec::new();
    if let Some(d_match) = DRAW_REGEX.captures(text).and_then(|cap| cap.get(1)) {
        let draw_count: u8 = d_match.as_str().parse().unwrap();
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::None,
            cost: EffectCost::None,
            target: EffectTarget::Player(PlayerTarget::PlayerSelf),
            body: vec![EffectAction::Draw(draw_count)],
        };
        effects.push(effect);
    } else if let Some(dd_match) = DISCARD_DRAW_REGEX.captures(text).and_then(|cap| cap.get(1)) {
        let draw_count: u8 = dd_match.as_str().parse().unwrap();
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::None,
            cost: EffectCost::None,
            target: EffectTarget::Player(PlayerTarget::PlayerSelf),
            body: vec![EffectAction::DiscardHand, EffectAction::Draw(draw_count)],
        };
        effects.push(effect);
    } else if let Some(ss_cap) = SIMPLE_STATUS_REGEX.captures(text)
        && let Some(target_str) = ss_cap.get(1).map(|m| m.as_str())
        && let Some(status) = ss_cap.get(2).map(|m| m.as_str()).and_then(parse_status)
    {
        let target = EffectTarget::Pokemon(PokemonEffectTarget::Single(
            if target_str.starts_with("This") {
                PokemonTargetSpec::PlayerActive
            } else {
                PokemonTargetSpec::OpponentActive
            },
        ));
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::None,
            cost: EffectCost::None,
            target,
            body: vec![EffectAction::ApplyConditions(status)],
        };
        effects.push(effect);
    } else if text == "This Pokémon recovers from all Special Conditions." {
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::None,
            cost: EffectCost::None,
            target: EffectTarget::Pokemon(PokemonEffectTarget::Single(
                PokemonTargetSpec::PlayerActive,
            )),
            body: vec![EffectAction::RecoverConditions],
        };
        effects.push(effect);
    } else if text
        == "Search your deck for a Basic Energy card, reveal it, and put it into your hand. Then, shuffle your deck."
    {
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::None,
            cost: EffectCost::None,
            target: EffectTarget::Player(PlayerTarget::PlayerSelf),
            body: vec![
                EffectAction::SearchDeck(
                    vec![CardTarget::Energy(EnergyCardTarget::Basic(None))],
                    SearchPlacement::Hand,
                    1,
                ),
                EffectAction::ShuffleDeck,
            ],
        };
        effects.push(effect);
    } else if text
        == "Search your deck for up to 2 Evolution Pokémon, reveal them, and put them in your hand. Then, shuffle your deck."
    {
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::None,
            cost: EffectCost::None,
            target: EffectTarget::Player(PlayerTarget::PlayerSelf),
            body: vec![
                EffectAction::SearchDeck(
                    vec![
                        CardTarget::Pokemon(PokemonCardTarget::Stage(PokemonStage::Stage1)),
                        CardTarget::Pokemon(PokemonCardTarget::Stage(PokemonStage::Stage2)),
                    ],
                    SearchPlacement::Hand,
                    2,
                ),
                EffectAction::ShuffleDeck,
            ],
        };
        effects.push(effect);
    } else if text
        == "Search your deck for a Basic Pokémon and put it onto your Bench. Then, shuffle your deck."
    {
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::None,
            cost: EffectCost::None,
            target: EffectTarget::Player(PlayerTarget::PlayerSelf),
            body: vec![
                EffectAction::SearchDeck(
                    vec![CardTarget::Pokemon(PokemonCardTarget::Stage(
                        PokemonStage::Basic,
                    ))],
                    SearchPlacement::Pokemon(PokemonTargetSpec::PlayerBench),
                    1,
                ),
                EffectAction::ShuffleDeck,
            ],
        };
        effects.push(effect);
    } else if text
        == "You can use this card only if you discard 2 other cards from your hand. Search your deck for a Pokémon, reveal it, and put it into your hand. Then, shuffle your deck."
    {
        let effect = Effect {
            timing: EffectTiming::Immediate,
            condition: EffectCondition::DiscardFromHand(2, vec![CardTarget::Any]),
            cost: EffectCost::None,
            target: EffectTarget::Player(PlayerTarget::PlayerSelf),
            body: vec![
                EffectAction::SearchDeck(
                    vec![CardTarget::Pokemon(PokemonCardTarget::Any)],
                    SearchPlacement::Pokemon(PokemonTargetSpec::PlayerBench),
                    1,
                ),
                EffectAction::ShuffleDeck,
            ],
        };
        effects.push(effect);
    }
    effects
}