use professor_core::CardDB;
use professor_core::card::{
    Card, CardData, Energy, EnergyType, Pokemon, PokemonAttribute, PokemonStage, SpecialEnergy,
    Trainer, TrainerAttribute, TrainerType,
};
use professor_core::interner::Interner;
use serde_json::{Map, Value};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Expected raw_cards to be an array")]
    InvalidRawCards,
    #[error("Expected card to be an object")]
    InvalidCard,
    #[error("Invalid data for key {0}, expected {1}")]
    InvalidCardData(&'static str, &'static str),
    #[error("Key {0} not found on card object")]
    KeyNotFound(&'static str),
}
pub type ParseResult<T> = Result<T, ParseError>;

pub struct ParseData {
    pub cards: CardDB,
    pub errors: Vec<ParseError>,
}

pub fn parse_value(raw_cards: Value) -> ParseResult<ParseData> {
    Ok(parse(
        raw_cards.as_array().ok_or(ParseError::InvalidRawCards)?,
    ))
}

pub fn parse(raw_cards: &Vec<Value>) -> ParseData {
    let mut errors: Vec<ParseError> = Vec::new();
    let mut strings = Interner::<String>::new();
    let mut card_data = Interner::<CardData>::new();
    let cards = raw_cards
        .iter()
        .filter_map(|card| {
            parse_card(card, &mut strings, &mut card_data).map_or_else(
                |err| {
                    errors.push(err);
                    None
                },
                |card| Some(card),
            )
        })
        .collect::<Vec<Card>>();
    ParseData {
        cards: CardDB {
            strings: strings.into_vec(),
            cards,
            card_data: card_data.into_vec(),
        },
        errors,
    }
}

fn get<'a>(map: &'a Map<String, Value>, key: &'static str) -> ParseResult<&'a Value> {
    map.get(key).ok_or(ParseError::KeyNotFound(key))
}

fn get_str<'a>(map: &'a Map<String, Value>, key: &'static str) -> ParseResult<&'a str> {
    get(map, key)?
        .as_str()
        .ok_or(ParseError::InvalidCardData(key, "string"))
}

fn get_arr<'a>(map: &'a Map<String, Value>, key: &'static str) -> ParseResult<&'a Vec<Value>> {
    get(map, key)?
        .as_array()
        .ok_or(ParseError::InvalidCardData(key, "array"))
}

fn get_u16(map: &Map<String, Value>, key: &'static str) -> ParseResult<u16> {
    let val = get(map, key)?;
    if val.is_u64() {
        Ok(val.as_u64().unwrap() as u16)
    } else {
        Ok(val
            .as_str()
            .and_then(|s| s.parse().ok())
            .ok_or(ParseError::InvalidCardData(key, "u16"))?)
    }
}

fn parse_card(
    card: &Value,
    strings: &mut Interner<String>,
    card_data: &mut Interner<CardData>,
) -> ParseResult<Card> {
    let card = card.as_object().ok_or(ParseError::InvalidCard)?;
    let set_code = get_str(card, "id")?
        .split_once('-')
        .ok_or(ParseError::InvalidCardData("id", "set code"))?
        .0;
    let set_code = strings.intern(set_code.to_string());

    let id: u16 = get_str(card, "number")?
        .parse()
        .or(Err(ParseError::InvalidCardData("number", "u16")))?;

    let name_str = get_str(card, "name")?;
    let name = strings.intern(name_str.to_string());

    let data = match get_str(card, "supertype")? {
        "Pokémon" => parse_pokemon(card, strings).map(CardData::Pokemon),
        "Trainer" => parse_trainer(card).map(CardData::Trainer),
        "Energy" => parse_energy(card, name_str).map(CardData::Energy),
        _ => Err(ParseError::InvalidCardData(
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
        set_code,
        id,
        data: card_data.intern(data),
    })
}

fn parse_pokemon(
    card: &Map<String, Value>,
    strings: &mut Interner<String>,
) -> ParseResult<Pokemon> {
    let r#type = get_arr(card, "types")?
        .first()
        .and_then(|t| t.as_str())
        .and_then(|t| parse_energy_type(t))
        .ok_or(ParseError::InvalidCardData("types", "EnergyType"))?;
    let base_hp = get_u16(card, "hp")?;
    let evolves_from = card
        .get("evolvesFrom")
        .map(|v| {
            v.as_str()
                .ok_or(ParseError::InvalidCardData("evolvesFrom", "string"))
        })
        .transpose()?
        .map(|s| strings.intern(s.to_string()));
    let weakness = card
        .get("weakness")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|v| v.as_object())
        .and_then(|obj| obj.get("type"))
        .map(|v| {
            v.as_str()
                .and_then(|s| parse_energy_type(s))
                .ok_or(ParseError::InvalidCardData("weakness", "EnergyType"))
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
                .and_then(|s| parse_energy_type(s))
                .ok_or(ParseError::InvalidCardData("weakness", "EnergyType"))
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
        .ok_or(ParseError::InvalidCardData("subtypes", "PokemonStage"))?;
    let attributes = match subtypes.get(1..) {
        Some(attrs) => parse_pokemon_attrs(attrs)?,
        None => Vec::new(),
    };

    Ok(Pokemon {
        r#type,
        base_hp,
        evolves_from,
        weakness,
        resistance,
        retreat_cost,
        stage,
        attributes,
    })
}

fn parse_trainer(card: &Map<String, Value>) -> ParseResult<Trainer> {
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
        .ok_or(ParseError::InvalidCardData("subtypes", "TrainerType"))?;
    let attributes = match subtypes.get(1..) {
        Some(attrs) => parse_trainer_attrs(attrs)?,
        None => Vec::new(),
    };
    Ok(Trainer { r#type, attributes })
}

fn parse_energy(card: &Map<String, Value>, name: &str) -> ParseResult<Energy> {
    let subtypes = get_arr(card, "subtypes")?;
    let energy = subtypes
        .first()
        .and_then(|v| v.as_str())
        .and_then(|s| match s {
            "Basic" => Some(
                name.split(' ')
                    .nth(1)
                    .and_then(|s| parse_energy_type(s))
                    .map(|t| Energy::Basic(t))
                    .ok_or(ParseError::InvalidCardData("name", "EnergyType")),
            ),
            "Special" => Some(Ok(Energy::Special(SpecialEnergy {}))),
            _ => None,
        })
        .transpose()?
        .ok_or(ParseError::InvalidCardData("subtypes", "Energy"))?;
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

fn parse_pokemon_attrs(attrs: &[Value]) -> ParseResult<Vec<PokemonAttribute>> {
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
                .ok_or(ParseError::InvalidCardData("subtypes", "PokemonAttribute"))
        })
        .collect()
}

fn parse_trainer_attrs(attrs: &[Value]) -> ParseResult<Vec<TrainerAttribute>> {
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
                .ok_or(ParseError::InvalidCardData("subtypes", "TrainerAttribute"))
        })
        .collect()
}
