// #[cfg(test)]
// mod tests {
//     use super::*;
// }

use professor_core::card::{
    Card, CardData, Energy, EnergyType, Pokemon, PokemonAttribute, PokemonStage, SharedString,
    SpecialEnergy, Trainer, TrainerAttribute, TrainerType,
};
use professor_data::CardDB;
use serde_json::{Map, Value};
use std::collections::HashMap;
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

struct SharedStrings {
    map: HashMap<String, usize>,
    strings: Vec<SharedString>,
}
impl SharedStrings {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
            strings: Vec::new(),
        }
    }
    fn get_or_insert(&mut self, s: String) -> SharedString {
        let i = self.map.entry(s).or_insert_with_key(|key| {
            self.strings.push(SharedString::from(key.clone()));
            self.strings.len() - 1
        });
        SharedString::clone(&self.strings[*i])
    }
}

pub fn parse(raw_cards: Value) -> ParseResult<ParseData> {
    let mut errors: Vec<ParseError> = Vec::new();
    let mut shared_strings = SharedStrings::new();
    let cards = raw_cards
        .as_array()
        .ok_or(ParseError::InvalidRawCards)?
        .iter()
        .map_while(|card| {
            parse_card(card, &mut shared_strings).map_or_else(
                |err| {
                    errors.push(err);
                    None
                },
                |card| Some(card),
            )
        })
        .collect::<Vec<Card>>();
    Ok(ParseData {
        cards: CardDB {
            strings: shared_strings.strings,
            cards,
        },
        errors,
    })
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

fn parse_card(card: &Value, shared_strings: &mut SharedStrings) -> ParseResult<Card> {
    let card = card.as_object().ok_or(ParseError::InvalidCard)?;
    let set_code = get_str(card, "id")?
        .split_once('-')
        .ok_or(ParseError::InvalidCardData("id", "set code"))?
        .0
        .to_string();
    let set_code = shared_strings.get_or_insert(set_code);
    let id: u16 = get_str(card, "number")?
        .parse()
        .or(Err(ParseError::InvalidCardData("number", "u16")))?;
    let name = get_str(card, "name")?.to_string();
    let name = shared_strings.get_or_insert(name);
    let data: CardData = match get_str(card, "supertype")? {
        "Pokémon" => CardData::Pokemon(parse_pokemon(card, shared_strings)?),
        "Trainer" => CardData::Trainer(parse_trainer(card)?),
        "Energy" => CardData::Energy(parse_energy(card, &name)?),
        _ => {
            return Err(ParseError::InvalidCardData(
                "supertype",
                "[Pokémon|Trainer|Energy]",
            ));
        }
    };
    Ok(Card {
        name,
        set_code,
        id,
        data,
    })
}

fn parse_pokemon(
    card: &Map<String, Value>,
    shared_strings: &mut SharedStrings,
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
        .map(|s| shared_strings.get_or_insert(s.to_string()));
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
    let retreat_cost = get_u16(card, "convertedRetreatCost")? as u8;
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
            "Tool" => Some(TrainerType::Tool),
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

fn parse_energy(card: &Map<String, Value>, name: &String) -> ParseResult<Energy> {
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
        "Grass" => EnergyType::Grass,
        "Fire" => EnergyType::Fire,
        "Water" => EnergyType::Water,
        "Electric" => EnergyType::Electric,
        "Psychic" => EnergyType::Psychic,
        "Fighting" => EnergyType::Fighting,
        "Dark" => EnergyType::Dark,
        "Metal" => EnergyType::Metal,
        "Colorless" => EnergyType::Colorless,
        "Dragon" => EnergyType::Dragon,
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
