use crate::aspect::AspectList;
use crate::essentia::Alembic;
use crate::trees::Dice;

pub const FURNACE_CAP: i32 = 50;
pub const ADVANCED_CAP: i32 = 500;
pub const ADVANCED_PULL: i32 = 50;
pub const ADVANCED_PERIOD: i64 = 5;
pub const FIRE: &str = "ignis";
pub const ENTROPY: &str = "perditio";
pub const WATER: &str = "aqua";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Furnace {
    pub aspects: AspectList,
    pub burn: i32,
    pub burn_max: i32,
    pub cook: i32,
    pub speed_boost: bool,
}

impl Furnace {
    pub fn vis(&self) -> i32 {
        self.aspects.visible_size()
    }

    pub fn smelt_time(tags: i32, bellows: i32) -> i32 {
        let eff = (8 - bellows.clamp(0, 8)).max(1);
        tags * 10 * eff / 8
    }

    pub fn can_smelt(&self, input: Option<&AspectList>) -> bool {
        input.is_some_and(|t| !t.is_empty() && self.vis() + t.visible_size() <= FURNACE_CAP)
    }

    pub fn needs_fuel(&self, input: Option<&AspectList>) -> bool {
        self.burn == 0 && self.can_smelt(input)
    }

    pub fn fuel(&mut self, burn_time: i32, speed_boost: bool) {
        self.burn = burn_time;
        self.burn_max = burn_time;
        self.speed_boost = speed_boost;
    }

    pub fn step(&mut self, input: Option<&AspectList>, bellows: i32) -> Option<AspectList> {
        let smelting = self.burn > 0 && self.can_smelt(input);
        if self.burn > 0 {
            self.burn -= 1;
        }
        let tags = input?;
        if !smelting {
            self.cook = 0;
            return None;
        }
        self.cook += 1;
        if self.cook < Self::smelt_time(tags.visible_size(), bellows) {
            return None;
        }
        self.cook = 0;
        self.aspects.merge(tags);
        Some(tags.clone())
    }
}

pub fn feed_column(furnace: &mut Furnace, column: &mut [Alembic], dice: &mut dyn Dice) {
    let mut moved: Vec<String> = Vec::new();
    for alembic in column.iter_mut() {
        let Some(held) = alembic.aspect.clone() else {
            continue;
        };
        if alembic.wants(&held) && furnace.aspects.amount(&held) > 0 {
            alembic.add(&held, 1);
            furnace.aspects.remove(&held, 1);
            moved.push(held);
        }
    }
    let Some(empty) = column
        .iter_mut()
        .find(|a| a.amount == 0 || a.aspect.is_none())
    else {
        return;
    };
    let choice = match empty.filter.clone() {
        Some(f) => (furnace.aspects.amount(&f) > 0).then_some(f),
        None => {
            let names: Vec<String> = furnace
                .aspects
                .iter()
                .filter(|(t, _)| !moved.iter().any(|m| m == t))
                .map(|(t, _)| t.to_owned())
                .collect();
            if names.is_empty() {
                None
            } else {
                Some(names[dice.below(names.len() as u32) as usize].clone())
            }
        }
    };
    if let Some(aspect) = choice {
        if empty.add(&aspect, 1) == 0 {
            furnace.aspects.remove(&aspect, 1);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Advanced {
    pub aspects: AspectList,
    pub heat: i32,
    pub entropy: i32,
    pub water: i32,
    pub processed: i32,
}

impl Advanced {
    pub fn vis(&self) -> i32 {
        self.aspects.visible_size()
    }

    pub fn accept(&mut self, tags: &AspectList) -> bool {
        if self.processed != 0 || tags.is_empty() {
            return false;
        }
        let aa = tags.visible_size();
        if self.vis() + aa > ADVANCED_CAP
            || aa * 2 > self.heat
            || aa > self.entropy
            || aa > self.water
        {
            return false;
        }
        self.heat -= 2 * aa;
        self.entropy -= aa;
        self.water -= aa;
        self.processed = 5 + ((ADVANCED_CAP - self.heat).max(0) / 5);
        self.aspects.merge(tags);
        true
    }

    pub fn tick(&mut self, count: i64, drain: &mut dyn FnMut(&str, i32) -> i32) {
        if self.processed > 0 {
            self.processed -= 1;
        }
        if count % ADVANCED_PERIOD != 0 {
            return;
        }
        self.heat -= 1;
        if self.heat <= ADVANCED_CAP {
            self.heat += drain(FIRE, ADVANCED_PULL);
        }
        if self.entropy <= ADVANCED_CAP {
            self.entropy += drain(ENTROPY, ADVANCED_PULL);
        }
        if self.water <= ADVANCED_CAP {
            self.water += drain(WATER, ADVANCED_PULL);
        }
    }
}
