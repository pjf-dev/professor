use std::collections::HashMap;
use std::fmt::{Display, Formatter};

mod card;
mod effects;

pub use card::*;
pub use effects::*;


#[cfg(not(feature = "multi-thread"))]
pub type SharedCard = std::rc::Rc<Card>;
#[cfg(feature = "multi-thread")]
pub type SharedCard = std::sync::Arc<Card>;

#[derive(Debug, Eq, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CardDB {
    cards: Vec<SharedCard>,
    full_id_index: HashMap<CardID, usize>,
}

impl CardDB {
    pub fn new(cards: Vec<Card>) -> CardDB {
        // Build indexes
        let mut full_id_index = HashMap::with_capacity(cards.len());
        for (i, card) in cards.iter().enumerate() {
            full_id_index.insert(card.id.clone(), i);
        }
        let cards = cards.into_iter().map(SharedCard::new).collect();
        CardDB {
            cards,
            full_id_index,
        }
    }

    pub fn find_by_id(&self, id: &CardID) -> Option<SharedCard> {
        self.full_id_index
            .get(id)
            .map(|i| SharedCard::clone(&self.cards[*i]))
    }

    #[cfg(feature = "db-compare")]
    pub fn compare(&self, other: &Self) -> Result<(), String> {

        fn compare_effect(e_self: &Effect, e_other: &Effect) -> Result<(), String> {
            if e_self.timing != e_other.timing {
                return Err(format!("effect timing: {:?} != {:?}", e_self.timing, e_other.timing));
            }
            if e_self.condition != e_other.condition {
                return Err(format!("effect condition: {:?} != {:?}", e_self.condition, e_other.condition));
            }
            if e_self.cost != e_other.cost {
                return Err(format!("effect cost: {:?} != {:?}", e_self.cost, e_other.cost));
            }
            if e_self.target != e_other.target {
                // Maybe make this more descriptive?
                return Err(format!("effect target: {:?} != {:?}", e_self.target, e_other.target));
            }
            if e_self.body != e_other.body {
                // Maybe make this more descriptive?
                return Err(format!("effect body: {:?} != {:?}", e_self.body, e_other.body));
            }
            Ok(())
        }

        if self.cards.len() != other.cards.len() {
            return Err(format!("cards len: {} != {}", self.cards.len(), other.cards.len()));
        }
        if self.full_id_index.len() != other.full_id_index.len() {
            return Err(format!("full_id_index len: {} != {}", self.full_id_index.len(), other.full_id_index.len()));
        }
        let mut indexes = Vec::with_capacity(self.cards.len());
        for (card_id, index) in &self.full_id_index {
            match other.full_id_index.get(card_id) {
                Some(other_index) => indexes.push((*index, *other_index)),
                None => return Err(format!("Card {}-{} not found in other id index", card_id.set, card_id.number)),
            }
        }
        for (self_index, other_index) in indexes {
            let card_self = &self.cards[self_index];
            let card_other = &other.cards[other_index];
            'eq: {
                if card_self.id != card_other.id {
                    break 'eq Err(format!("id: {}-{} != {}-{}", card_self.id.set, card_self.id.number, card_other.id.set, card_other.id.number));
                }
                if card_self.name != card_other.name {
                    break 'eq Err(format!("name: {} != {}", card_self.name, card_other.name));
                }
                if card_self.img_url != card_other.img_url {
                    break 'eq Err(format!("img_url: {} != {}", card_self.img_url, card_other.img_url));
                }
                match (&card_self.data, &card_other.data) {
                    (CardData::Pokemon(p_self), CardData::Pokemon(p_other)) => {
                        if p_self.r#type != p_other.r#type {
                            break 'eq Err(format!("pokemon type: {:?} != {:?}", p_self.r#type, p_other.r#type));
                        }
                        if p_self.base_hp != p_other.base_hp {
                            break 'eq Err(format!("base hp: {} != {}", p_self.base_hp, p_other.base_hp));
                        }
                        if p_self.evolves_from != p_other.evolves_from {
                            break 'eq Err(format!("evolves from: {:?} != {:?}", p_self.evolves_from, p_other.evolves_from));
                        }
                        if p_self.weakness != p_other.weakness {
                            break 'eq Err(format!("weakness: {:?} != {:?}", p_self.weakness, p_other.weakness));
                        }
                        if p_self.resistance != p_other.resistance {
                            break 'eq Err(format!("resistance: {:?} != {:?}", p_self.resistance, p_other.resistance));
                        }
                        if p_self.retreat_cost != p_other.retreat_cost {
                            break 'eq Err(format!("retreat cost: {} != {}", p_self.retreat_cost, p_other.retreat_cost));
                        }
                        if p_self.stage != p_other.stage {
                            break 'eq Err(format!("stage: {:?} != {:?}", p_self.stage, p_other.stage));
                        }
                        if p_self.attributes != p_other.attributes {
                            break 'eq Err(format!("attributes: {:?} != {:?}", p_self.attributes, p_other.attributes));
                        }
                        for (a_self, a_other) in p_self.attacks.iter().zip(p_other.attacks.iter()) {
                            if a_self.base_damage != a_other.base_damage {
                                break 'eq Err(format!("attack base damage: {} != {}", a_self.base_damage, a_other.base_damage));
                            }
                            if a_self.energy_requirement != a_other.energy_requirement {
                                break 'eq Err(format!("attack energy requirement: {:?} != {:?}", a_self.energy_requirement, a_other.energy_requirement));
                            }
                            for (e_self, e_other) in a_self.effects.iter().zip(a_other.effects.iter()) {
                                if let Err(e) = compare_effect(e_self, e_other) {
                                    break 'eq Err(format!("attack {}", e));
                                }
                            }
                        }
                        for (ab_self, ab_other) in p_self.abilities.iter().zip(p_other.abilities.iter()) {
                            if ab_self.ability_type != ab_other.ability_type {
                                break 'eq Err(format!("ability type: {:?} != {:?}", ab_self.ability_type, ab_other.ability_type));
                            }
                            for (e_self, e_other) in ab_self.effects.iter().zip(ab_other.effects.iter()) {
                                if let Err(e) = compare_effect(e_self, e_other) {
                                    break 'eq Err(format!("ability {}", e));
                                }
                            }
                        }
                    },
                    (CardData::Energy(e_self), CardData::Energy(e_other)) => {
                        match (e_self, e_other) {
                            (Energy::Basic(t_self), Energy::Basic(t_other)) => {
                                if t_self != t_other {
                                    break 'eq Err(format!("basic energy type: {:?} != {:?}", t_self, t_other));
                                }
                            }
                            (Energy::Special(s_self), Energy::Special(s_other)) => {
                                for (e_self, e_other) in s_self.effects.iter().zip(s_other.effects.iter()) {
                                    if let Err(e) = compare_effect(e_self, e_other) {
                                        break 'eq Err(format!("special energy {e}"));
                                    }
                                }
                            },
                            (_, _) => {
                                break 'eq Err(format!("subtype: {:?} != {:?}", std::mem::discriminant(e_self), std::mem::discriminant(e_other)))
                            }
                        }
                    },
                    (CardData::Trainer(t_self), CardData::Trainer(t_other)) => {
                        if t_self.r#type != t_other.r#type {
                            break 'eq Err(format!("trainer type: {:?} != {:?}", t_self.r#type, t_other.r#type));
                        }
                        if t_self.attributes != t_other.attributes {
                            break 'eq Err(format!("trainer attributes: {:?} != {:?}", t_self.attributes, t_other.attributes));
                        }
                        for (e_self, e_other) in t_self.effects.iter().zip(t_other.effects.iter()) {
                            if let Err(e) = compare_effect(e_self, e_other) {
                                break 'eq Err(format!("trainer {e}"));
                            }
                        }
                    },
                    (_, _) => {
                        break 'eq Err(format!("supertype: {:?} != {:?}", std::mem::discriminant(&card_self.data), std::mem::discriminant(&card_other.data)))
                    }
                }
                Ok(())
            }.map_err(|e| format!("Cards `{}-{}` have a non-matching {}", card_self.id.set, card_self.id.number, e))?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerID {
    P1 = 0,
    P2 = 1,
}
impl PlayerID {
    pub fn from_u8(n: u8) -> Option<Self> {
        match n {
            0 => Some(PlayerID::P1),
            1 => Some(PlayerID::P2),
            _ => None,
        }
    }
    /// Invert player ID
    /// P1 -> P2
    /// P2 -> P1
    pub fn invert(&self) -> PlayerID {
        match self {
            PlayerID::P1 => PlayerID::P2,
            PlayerID::P2 => PlayerID::P1,
        }
    }
}

impl Display for PlayerID {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayerID::P1 => write!(f, "Player 1"),
            PlayerID::P2 => write!(f, "Player 2"),
        }
    }
}
