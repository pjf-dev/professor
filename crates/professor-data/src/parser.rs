use professor_core::{
    Attack, Card, CardDB, CardData, CardID, CardTarget, Effect, EffectAction, EffectCondition,
    EffectCost, EffectTarget, EffectTiming, Energy, EnergyCardTarget, EnergyType, PlayerTarget,
    Pokemon, PokemonAttribute, PokemonCardTarget, PokemonEffectTarget, PokemonStage,
    PokemonTargetSpec, SearchPlacement, SpecialEnergy, StatusFlags, Trainer, TrainerAttribute,
    TrainerType,
};
use regex::Regex;
use serde_json::{Map, Value};
use std::cell::LazyCell;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CardParseError {
    #[error("Expected raw_cards to be an array")]
    InvalidRawCards,
    #[error("Expected card to be an object")]
    InvalidCard,
    #[error("Expected attack to be an object")]
    InvalidAttack,
    #[error("Invalid data for key {0}, expected {1}")]
    InvalidCardData(&'static str, &'static str),
    #[error("Key {0} not found on card object")]
    KeyNotFound(&'static str),
}
pub type CardParseResult<T> = Result<T, CardParseError>;

pub struct CardParseData {
    pub cards: CardDB,
    pub errors: Vec<CardParseError>,
}

pub fn parse_all(raw_cards: &[Value]) -> CardParseData {
    let mut errors: Vec<CardParseError> = Vec::new();
    let cards = raw_cards
        .iter()
        .filter_map(|card| {
            parse_card(card).map_or_else(
                |err| {
                    errors.push(err);
                    None
                },
                Some,
            )
        })
        .collect::<Vec<Card>>();
    CardParseData {
        cards: CardDB::new(cards),
        errors,
    }
}

fn get<'a>(map: &'a Map<String, Value>, key: &'static str) -> CardParseResult<&'a Value> {
    map.get(key).ok_or(CardParseError::KeyNotFound(key))
}

fn get_str<'a>(map: &'a Map<String, Value>, key: &'static str) -> CardParseResult<&'a str> {
    get(map, key)?
        .as_str()
        .ok_or(CardParseError::InvalidCardData(key, "string"))
}

fn get_arr<'a>(map: &'a Map<String, Value>, key: &'static str) -> CardParseResult<&'a Vec<Value>> {
    get(map, key)?
        .as_array()
        .ok_or(CardParseError::InvalidCardData(key, "array"))
}

fn get_u16(map: &Map<String, Value>, key: &'static str) -> CardParseResult<u16> {
    let val = get(map, key)?;
    if val.is_u64() {
        Ok(val.as_u64().unwrap() as u16)
    } else {
        Ok(val
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or(CardParseError::InvalidCardData(key, "u16"))?)
    }
}

fn parse_card(card: &Value) -> CardParseResult<Card> {
    let card = card.as_object().ok_or(CardParseError::InvalidCard)?;
    let set_code = get_str(card, "id")?
        .split_once('-')
        .ok_or(CardParseError::InvalidCardData("id", "set code"))?
        .0;

    let id: u16 = get_str(card, "number")?
        .parse()
        .or(Err(CardParseError::InvalidCardData("number", "u16")))?;

    let card_id = CardID::new(set_code, id);

    let name_str = get_str(card, "name")?;
    let name = name_str.to_string();

    let images = card
        .get("images")
        .and_then(|i| i.as_object())
        .ok_or(CardParseError::InvalidCardData("images", "object"))?;
    let img_url = get_str(images, "large")?.to_string();

    let data = match get_str(card, "supertype")? {
        "Pokémon" => parse_pokemon(card).map(CardData::Pokemon),
        "Trainer" => parse_trainer(card).map(CardData::Trainer),
        "Energy" => parse_energy(card, name_str).map(CardData::Energy),
        _ => Err(CardParseError::InvalidCardData(
            "supertype",
            "[Pokémon|Trainer|Energy]",
        )),
    };
    let data = match data {
        Ok(data) => data,
        Err(err) => {
            println!("Error found on card {id}: {err}");
            return Err(err);
        }
    };
    Ok(Card {
        name,
        id: card_id,
        data,
        img_url,
    })
}

fn parse_pokemon(card: &Map<String, Value>) -> CardParseResult<Pokemon> {
    let r#type = get_arr(card, "types")?
        .first()
        .and_then(|t| t.as_str())
        .and_then(parse_energy_type)
        .ok_or(CardParseError::InvalidCardData("types", "EnergyType"))?;
    let base_hp = get_u16(card, "hp")?;
    let evolves_from = card
        .get("evolvesFrom")
        .map(|v| {
            v.as_str()
                .ok_or(CardParseError::InvalidCardData("evolvesFrom", "string"))
        })
        .transpose()?
        .map(|s| s.to_string());
    let weakness = card
        .get("weakness")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|v| v.as_object())
        .and_then(|obj| obj.get("type"))
        .map(|v| {
            v.as_str()
                .and_then(parse_energy_type)
                .ok_or(CardParseError::InvalidCardData("weakness", "EnergyType"))
        })
        .transpose()?;
    let resistance = card
        .get("resistance")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|v| v.as_object())
        .and_then(|obj| obj.get("type"))
        .map(|v| {
            v.as_str()
                .and_then(parse_energy_type)
                .ok_or(CardParseError::InvalidCardData("weakness", "EnergyType"))
        })
        .transpose()?;
    let retreat_cost = get_u16(card, "convertedRetreatCost").unwrap_or(0) as u8; // No retreat cost key == no retreat cost
    let subtypes = get_arr(card, "subtypes")?;
    let stage = subtypes
        .first()
        .and_then(|v| v.as_str())
        .and_then(|s| match s {
            "Basic" => Some(PokemonStage::Basic),
            "Stage 1" => Some(PokemonStage::Stage1),
            "Stage 2" => Some(PokemonStage::Stage2),
            _ => None,
        })
        .ok_or(CardParseError::InvalidCardData("subtypes", "PokemonStage"))?;
    let attributes = match subtypes.get(1..) {
        Some(attrs) => parse_pokemon_attrs(attrs)?,
        None => Vec::new(),
    };
    let attacks = get_arr(card, "attacks").and_then(parse_attacks)?;

    Ok(Pokemon {
        r#type,
        base_hp,
        evolves_from,
        weakness,
        resistance,
        retreat_cost,
        stage,
        attributes,
        attacks,
        ability: None, // TODO: Parse ability
    })
}

fn parse_attacks(raw_attacks: &Vec<Value>) -> CardParseResult<Vec<Attack>> {
    let mut attacks: Vec<Attack> = Vec::with_capacity(raw_attacks.len());

    for raw_attack in raw_attacks {
        let raw_attack = raw_attack.as_object().ok_or(CardParseError::InvalidAttack)?;

        let energy_requirement = get_arr(raw_attack, "cost")?
            .iter()
            .map(|energy_str| {
                energy_str
                    .as_str()
                    .and_then(parse_energy_type)
                    .ok_or(CardParseError::InvalidCardData("cost", "EnergyType"))
            })
            .collect::<Result<Vec<_>, _>>()?;

        let text = get_str(raw_attack, "text")?;
        if text.is_empty() {
            // Simple attack
            let damage = get_u16(raw_attack, "damage")?;

            attacks.push(Attack {
                energy_requirement,
                base_damage: damage,
                effects: vec![],
            });
        } else {
            // Complex attack | TODO
            let damage_str = get_str(raw_attack, "damage")?;
            let base_damage: u16 = if let Some(plus_idx) = damage_str.find("+") {
                damage_str[..plus_idx]
                    .parse()
                    .map_err(|_| CardParseError::InvalidCardData("damage", "u16"))?
            } else if damage_str.contains("×") || damage_str.is_empty() {
                0
            } else {
                get_u16(raw_attack, "damage")?
            };
            // Push attack
            let attack = Attack {
                energy_requirement,
                base_damage,
                effects: parse_effects(text),
            };
            attacks.push(attack)
        }
    }

    Ok(attacks)
}

const DISCARD_DRAW_REGEX: LazyCell<Regex> =
    LazyCell::new(|| Regex::new(r"^Discard your hand and draw ([1-9]) cards\.$").unwrap());
const DRAW_REGEX: LazyCell<Regex> =
    LazyCell::new(|| Regex::new(r"^Draw ([1-9]) cards\.$").unwrap());
const SIMPLE_STATUS_REGEX: LazyCell<Regex> = LazyCell::new(|| {
    Regex::new(r"^(This|Your opponent's Active) Pokémon is now (Asleep|Poisoned|Burned|Confused|Paralyzed)\.$").unwrap()
});

// TODO: More effects
fn parse_effects(text: &str) -> Vec<Effect> {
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

fn parse_trainer(card: &Map<String, Value>) -> CardParseResult<Trainer> {
    let subtypes = get_arr(card, "subtypes")?;
    let r#type = subtypes
        .first()
        .and_then(|v| v.as_str())
        .and_then(|s| match s {
            "Item" => Some(TrainerType::Item),
            "Pokémon Tool" => Some(TrainerType::Tool),
            "Supporter" => Some(TrainerType::Supporter),
            "Stadium" => Some(TrainerType::Stadium),
            _ => None,
        })
        .ok_or(CardParseError::InvalidCardData("subtypes", "TrainerType"))?;
    let attributes = match subtypes.get(1..) {
        Some(attrs) => parse_trainer_attrs(attrs)?,
        None => Vec::new(),
    };
    let effect_str = get_arr(card, "rules")?
        .first()
        .and_then(|v| v.as_str())
        .ok_or(CardParseError::InvalidCardData("rules", "string"))?;
    let effects = parse_effects(effect_str);
    Ok(Trainer {
        r#type,
        attributes,
        effects,
    })
}

fn parse_energy(card: &Map<String, Value>, name: &str) -> CardParseResult<Energy> {
    let subtypes = get_arr(card, "subtypes")?;
    let energy = subtypes
        .first()
        .and_then(|v| v.as_str())
        .and_then(|s| match s {
            "Basic" => Some(
                name.split(' ')
                    .nth(1)
                    .and_then(parse_energy_type)
                    .map(Energy::Basic)
                    .ok_or(CardParseError::InvalidCardData("name", "EnergyType")),
            ),
            "Special" => Some(Ok(Energy::Special(SpecialEnergy {
                effects: vec![], // TODO: Parse effects
            }))),
            _ => None,
        })
        .transpose()?
        .ok_or(CardParseError::InvalidCardData("subtypes", "Energy"))?;
    Ok(energy)
}

fn parse_energy_type(type_str: &str) -> Option<EnergyType> {
    let energy_type = match type_str.to_lowercase().as_str() {
        "grass" => EnergyType::Grass,
        "fire" => EnergyType::Fire,
        "water" => EnergyType::Water,
        "lightning" => EnergyType::Lightning,
        "psychic" => EnergyType::Psychic,
        "fighting" => EnergyType::Fighting,
        "darkness" => EnergyType::Darkness,
        "metal" => EnergyType::Metal,
        "colorless" => EnergyType::Colorless,
        "dragon" => EnergyType::Dragon,
        _ => return None,
    };
    Some(energy_type)
}

fn parse_pokemon_attrs(attrs: &[Value]) -> CardParseResult<Vec<PokemonAttribute>> {
    attrs
        .iter()
        .map(|attr| {
            attr.as_str()
                .and_then(|s| match s {
                    "ex" => Some(PokemonAttribute::ex),
                    "Future" => Some(PokemonAttribute::Future),
                    "Ancient" => Some(PokemonAttribute::Ancient),
                    "Tera" => Some(PokemonAttribute::Tera),
                    _ => None,
                })
                .ok_or(CardParseError::InvalidCardData("subtypes", "PokemonAttribute"))
        })
        .collect()
}

fn parse_trainer_attrs(attrs: &[Value]) -> CardParseResult<Vec<TrainerAttribute>> {
    attrs
        .iter()
        .map(|attr| {
            attr.as_str()
                .and_then(|s| match s {
                    "Future" => Some(TrainerAttribute::Future),
                    "Ancient" => Some(TrainerAttribute::Ancient),
                    "Ace" => Some(TrainerAttribute::Ace),
                    _ => None,
                })
                .ok_or(CardParseError::InvalidCardData("subtypes", "TrainerAttribute"))
        })
        .collect()
}
