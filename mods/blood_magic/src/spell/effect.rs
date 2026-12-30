use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Element {
    Fire,
    Ice,
    Wind,
    Earth,
}

impl Element {
    pub fn from_meta(meta: u8) -> Self {
        match meta {
            1 => Self::Ice,
            2 => Self::Wind,
            3 => Self::Earth,
            _ => Self::Fire,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Modifier {
    #[default]
    Default,
    Offensive,
    Defensive,
    Environmental,
}

impl Modifier {
    pub fn from_meta(meta: u8) -> Self {
        match meta {
            1 => Self::Offensive,
            2 => Self::Defensive,
            3 => Self::Environmental,
            _ => Self::Default,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enhancement {
    Power,
    Cost,
    Potency,
}

pub fn enhancement_from_meta(meta: u8) -> (Enhancement, u8) {
    let kind = match meta {
        0..=4 => Enhancement::Power,
        10..=14 => Enhancement::Potency,
        _ => Enhancement::Cost,
    };
    let limit = match meta {
        0..=14 => meta % 5 + 1,
        _ => 0,
    };
    (kind, limit)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Levels {
    pub power: u8,
    pub cost: u8,
    pub potency: u8,
}

impl Levels {
    pub fn get(&self, kind: Enhancement) -> u8 {
        match kind {
            Enhancement::Power => self.power,
            Enhancement::Cost => self.cost,
            Enhancement::Potency => self.potency,
        }
    }

    pub fn bump(&mut self, kind: Enhancement) {
        let level = match kind {
            Enhancement::Power => &mut self.power,
            Enhancement::Cost => &mut self.cost,
            Enhancement::Potency => &mut self.potency,
        };
        *level = level.saturating_add(1);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellEffect {
    pub element: Element,
    pub modifier: Modifier,
    pub levels: Levels,
}

impl SpellEffect {
    pub fn new(element: Element) -> Self {
        Self {
            element,
            modifier: Modifier::Default,
            levels: Levels::default(),
        }
    }
}
