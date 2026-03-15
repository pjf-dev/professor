use crate::types::*;
use serde::de::{Error, IgnoredAny, IntoDeserializer, MapAccess, Unexpected, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::fmt::Formatter;

impl<'de> Deserialize<'de> for CardID {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        let mut id_str = String::deserialize(deserializer)?;
        let i = id_str.find('-').ok_or(D::Error::invalid_value(Unexpected::Str(&id_str), &"hyphen (-) in {set}-{id}"))?;
        let number = id_str[i+1..].parse::<u16>().map_err(|_| D::Error::invalid_value(Unexpected::Str(&id_str), &"valid u16 card number"))?;
        id_str.truncate(i); // Chop off -{id}
        match id_str.len() {
            0 => Err(D::Error::invalid_length(0, &"non-empty set code")),
            _ => Ok(CardID { set: id_str, number }),
        }
    }
}

impl<'de> Deserialize<'de> for Card {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        struct CardVisitor;
        impl<'de> Visitor<'de> for CardVisitor {
            type Value = Card;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("a Card struct")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>,
            {
                let mut name = None;
                let mut id = None;
                let mut img_url = None;
                let mut supertype = None;
                let mut subtype = None;
                // let capacity = map.size_hint().unwrap_or(5) - 4;
                let mut rest = Map::with_capacity(map.size_hint().unwrap_or(5) - 4);
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "name" => {
                            if name.is_some() {
                                return Err(A::Error::duplicate_field("name"));
                            }
                            name = Some(map.next_value::<String>()?);
                        },
                        "id" => {
                            if id.is_some() {
                                return Err(A::Error::duplicate_field("id"));
                            }
                            id = Some(map.next_value::<CardID>()?);
                        },
                        "images" => {
                            #[derive(Deserialize)]
                            struct Images {
                                large: String,
                                // small: String,
                            }

                            if img_url.is_some() {
                                return Err(A::Error::duplicate_field("images"));
                            }
                            let images = map.next_value::<Images>()?;
                            img_url = Some(images.large);
                        },
                        "supertype" => {
                            if supertype.is_some() {
                                return Err(A::Error::duplicate_field("supertype"));
                            }
                            supertype = Some(map.next_value::<String>()?);
                        },
                        "subtypes" => {
                            if subtype.is_some() {
                                return Err(A::Error::duplicate_field("subtypes"));
                            }
                            let mut subtypes = map.next_value::<Vec<String>>()?;
                            if subtypes.len() > 0 {
                                // subtype = Some(subtypes.swap_remove(0));
                                // temp for 100% compatability with old parser
                                subtype = Some(subtypes.remove(0));
                                rest.insert("attributes".into(), subtypes.into());
                            } else {
                                return Err(A::Error::invalid_length(0, &"subtypes length > 0"));
                            }
                        },
                        _ => {
                            rest.insert(key, map.next_value::<Value>()?);
                        }
                    }
                }
                let name = name.ok_or(A::Error::missing_field("name"))?;
                let id = id.ok_or(A::Error::missing_field("id"))?;
                let img_url = img_url.ok_or(A::Error::missing_field("images"))?;
                let supertype = supertype.ok_or(A::Error::missing_field("supertype"))?;
                let subtype = subtype.ok_or(A::Error::missing_field("subtype"))?;
                if supertype == "Energy" && subtype == "Basic" {
                    rest.insert("name".into(), Value::String(name.clone()));
                }
                rest.insert("supertype".into(), Value::String(supertype));
                rest.insert("subtype".into(), Value::String(subtype));
                let data = CardData::deserialize(rest.into_deserializer())
                    .map_err(A::Error::custom)?;
                Ok(Card {
                    name,
                    id,
                    img_url,
                    data,
                })
            }
        }
        deserializer.deserialize_map(CardVisitor)
    }
}

pub fn deserialize_basic_energy<'de, D>(deserializer: D) -> Result<EnergyType, D::Error>
where
    D: Deserializer<'de>
{
    struct BasicEnergyVisitor;
    impl<'de> Visitor<'de> for BasicEnergyVisitor {
        type Value = EnergyType;

        fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
            formatter.write_str("the name of a Basic Energy card")
        }

        fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
        where
            E: Error,
        {
            let e_str = v.split(' ').nth(1)
                .ok_or(E::invalid_value(Unexpected::Str(v), &"type in `Basic {type} Energy`"))?;
            EnergyType::deserialize(e_str.into_deserializer())
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: MapAccess<'de>,
        {
            let mut name = None;
            while let Some(key) = map.next_key::<String>()? {
                match key.as_str() {
                    "name" => {
                        if name.is_some() {
                            return Err(A::Error::duplicate_field("name"));
                        }
                        name = Some(map.next_value::<String>()?)
                    },
                    _ => {
                        // Ignore unknown fields
                        map.next_value::<IgnoredAny>()?;
                    }
                }
            }
            let name: String = name.ok_or(A::Error::missing_field("name"))?;
            self.visit_str(&name)
        }
    }
    deserializer.deserialize_any(BasicEnergyVisitor)
}

impl<'de> Deserialize<'de> for SpecialEnergy {
    fn deserialize<D>(_deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        // Todo: Parse Special Energy effects
        Ok(SpecialEnergy {
            effects: Vec::new(),
        })
    }
}

impl<'de> Deserialize<'de> for Pokemon {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        struct PokemonVisitor;
        impl<'de> Visitor<'de> for PokemonVisitor {
            type Value = Pokemon;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("a Pokemon struct")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>
            {
                #[derive(Deserialize)]
                struct Weakness {
                    #[serde(rename = "type")]
                    r#type: EnergyType,
                    // value: String,
                }
                type Resistance = Weakness;

                let mut r#type = None;
                let mut base_hp = None;
                let mut evolves_from = None;
                let mut weakness = None;
                let mut resistance = None;
                let mut retreat_cost = None;
                let mut stage = None;
                let mut attributes = None;
                let mut attacks = None;
                let mut abilities = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "types" => {
                            if r#type.is_some() {
                                return Err(A::Error::duplicate_field("types"));
                            }
                            let types = map.next_value::<Vec<EnergyType>>()?;
                            r#type = Some(types.into_iter().nth(0)
                                .ok_or(A::Error::invalid_length(0, &"types length > 0"))?);
                        },
                        "hp" => {
                            if base_hp.is_some() {
                                return Err(A::Error::duplicate_field("hp"));
                            }
                            let hp_str = map.next_value::<String>()?;
                            let hp = hp_str.parse::<u16>()
                                .map_err(|_| A::Error::invalid_value(Unexpected::Str(&hp_str), &"hp string as valid u16"))?;
                            base_hp = Some(hp);
                        },
                        "evolvesFrom" => {
                            if evolves_from.is_some() {
                                return Err(A::Error::duplicate_field("evolvesFrom"));
                            }
                            evolves_from = Some(map.next_value::<String>()?);
                        },
                        "weaknesses" => {
                            if weakness.is_some() {
                                return Err(A::Error::duplicate_field("weaknesses"));
                            }
                            let weaknesses = map.next_value::<Vec<Weakness>>()?;
                            weakness = Some(weaknesses.into_iter().nth(0)
                                .ok_or(A::Error::invalid_length(0, &"weaknesses length > 0"))?.r#type);
                        },
                        "resistances" => {
                            if resistance.is_some() {
                                return Err(A::Error::duplicate_field("resistances"));
                            }
                            let resistances = map.next_value::<Vec<Resistance>>()?;
                            resistance = Some(resistances.into_iter().nth(0)
                                .ok_or(A::Error::invalid_length(0, &"resistances length > 0"))?.r#type);
                        },
                        "convertedRetreatCost" => {
                            if retreat_cost.is_some() {
                                return Err(A::Error::duplicate_field("convertedRetreatCost"));
                            }
                            retreat_cost = Some(map.next_value::<u8>()?);
                        },
                        "subtype" => {
                            if stage.is_some() {
                                return Err(A::Error::duplicate_field("subtype"));
                            }
                            stage = Some(map.next_value::<PokemonStage>()?);
                        },
                        "attributes" => {
                            if attributes.is_some() {
                                return Err(A::Error::duplicate_field("attributes"));
                            }
                            attributes = Some(map.next_value::<Vec<PokemonAttribute>>()?);
                        },
                        "attacks" => {
                            if attacks.is_some() {
                                return Err(A::Error::duplicate_field("attacks"));
                            }
                            attacks = Some(map.next_value::<Vec<Attack>>()?)
                        },
                        "abilities" => {
                            if abilities.is_some() {
                                return Err(A::Error::duplicate_field("abilities"));
                            }
                            abilities = Some(map.next_value::<Vec<Ability>>()?)
                        }
                        _ => {
                            // Ignore unknown fields
                            map.next_value::<IgnoredAny>()?;
                        },
                    }
                }
                let r#type = r#type.ok_or(A::Error::missing_field("types"))?;
                let base_hp = base_hp.ok_or(A::Error::missing_field("hp"))?;
                let retreat_cost = retreat_cost.unwrap_or(0);
                let stage = stage.ok_or(A::Error::missing_field("subtype"))?;
                let attributes = attributes.ok_or(A::Error::missing_field("attributes"))?;
                let attacks = attacks.ok_or(A::Error::missing_field("attacks"))?;
                let abilities = abilities.unwrap_or(Vec::new());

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
                    abilities,
                })
            }
        }
        deserializer.deserialize_map(PokemonVisitor)
    }
}

impl<'de> Deserialize<'de> for Attack {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        struct AttackVisitor;
        impl<'de> Visitor<'de> for AttackVisitor {
            type Value = Attack;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("an Attack struct")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>
            {
                let mut energy_requirement = None;
                let mut base_damage = None;
                let mut effects = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "cost" => {
                            if energy_requirement.is_some() {
                                return Err(A::Error::duplicate_field("cost"));
                            }
                            energy_requirement = Some(map.next_value::<Vec<EnergyType>>()?);
                        },
                        "damage" => {
                            if base_damage.is_some() {
                                return Err(A::Error::duplicate_field("damage"));
                            }
                            let mut damage_str = map.next_value::<String>()?;
                            let parse_u16 = |s: String| -> Result<u16, _> {
                                s.parse::<u16>()
                                    .map_err(|_| A::Error::invalid_value(Unexpected::Str(&s), &"damage string as valid u16"))
                            };
                            let damage: u16 = match damage_str.chars().last() {
                                Some('+') | Some('-') => {
                                    damage_str.pop();
                                    parse_u16(damage_str)?
                                },
                                Some('×') | None => {
                                    0
                                },
                                _ => {
                                    parse_u16(damage_str)?
                                }
                            };
                            base_damage = Some(damage);
                        },
                        "text" => {
                            let text = map.next_value::<String>()?;
                            // Todo: Full attack parsing
                            effects = Some(super::old::parse_effects(text.as_str()));
                        },
                        _ => {
                            // Ignore unknown fields
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                let energy_requirement = energy_requirement
                    .ok_or(A::Error::missing_field("cost"))?;
                let base_damage = base_damage
                    .ok_or(A::Error::missing_field("damage"))?;
                let effects = effects.unwrap_or(Vec::new());

                Ok(Attack {
                    energy_requirement,
                    base_damage,
                    effects,
                })
            }
        }
        deserializer.deserialize_map(AttackVisitor)
    }
}

impl<'de> Deserialize<'de> for Ability {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        struct AbilityVisitor;
        impl<'de> Visitor<'de> for AbilityVisitor {
            type Value = Ability;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("an Ability struct")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>
            {
                let mut ability_type = None;
                let mut effects = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "type" => {
                            if ability_type.is_some() {
                                return Err(A::Error::duplicate_field("type"));
                            }
                            ability_type = Some(map.next_value::<AbilityType>()?);
                        },
                        "text" => {
                            if effects.is_some() {
                                return Err(A::Error::duplicate_field("text"));
                            }
                            let _text = map.next_value::<String>()?;
                            // Todo: Parse ability text
                            effects = Some(Vec::new());
                        },
                        _ => {
                            // Ignore unknown fields
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                let ability_type = ability_type.ok_or(A::Error::missing_field("type"))?;
                let effects = effects.ok_or(A::Error::missing_field("text"))?;
                Ok(Ability {
                    ability_type,
                    effects,
                })
            }
        }
        deserializer.deserialize_map(AbilityVisitor)
    }
}

impl<'de> Deserialize<'de> for Trainer {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>
    {
        struct TrainerVisitor;
        impl<'de> Visitor<'de> for TrainerVisitor {
            type Value = Trainer;

            fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
                formatter.write_str("a Trainer struct")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: MapAccess<'de>
            {
                let mut r#type = None;
                let mut attributes = None;
                let mut effects = None;
                while let Some(key) = map.next_key::<String>()? {
                    match key.as_str() {
                        "subtype" => {
                            if r#type.is_some() {
                                return Err(A::Error::duplicate_field("subtype"));
                            }
                            r#type = Some(map.next_value::<TrainerType>()?);
                        },
                        "attributes" => {
                            if attributes.is_some() {
                                return Err(A::Error::duplicate_field("attributes"));
                            }
                            attributes = Some(map.next_value::<Vec<TrainerAttribute>>()?);
                        },
                        "rules" => {
                            if effects.is_some() {
                                return Err(A::Error::duplicate_field("rules"));
                            }
                            let rules = map.next_value::<Vec<String>>()?;
                            // Todo: Full trainer text parsing
                            // Only parse first rule to be consistent with old parser
                            let rule = rules.first()
                                .ok_or(A::Error::invalid_length(0, &"rules length > 0"))?;
                            effects = Some(super::old::parse_effects(rule));
                        },
                        _ => {
                            // Ignore unknown fields
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                let r#type = r#type.ok_or(A::Error::missing_field("subtype"))?;
                let attributes = attributes.ok_or(A::Error::missing_field("attributes"))?;
                let effects = effects.ok_or(A::Error::missing_field("rules"))?;
                Ok(Trainer {
                    r#type,
                    attributes,
                    effects,
                })
            }
        }
        deserializer.deserialize_map(TrainerVisitor)
    }
}