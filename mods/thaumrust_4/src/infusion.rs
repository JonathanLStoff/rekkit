use crate::aspect::AspectList;
use crate::trees::Dice;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ROLL: u32 = 500;
pub const CYCLE_TICKS: i64 = 10;
pub const CHECK_IDLE: i64 = 100;
pub const CHECK_BUSY: i64 = 20;
pub const EJECT_SIDES: u32 = 6;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultStack {
    pub id: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipe {
    pub research: String,
    pub instability: i32,
    pub aspects: BTreeMap<String, i32>,
    pub centre: String,
    pub components: Vec<String>,
    pub result: ResultStack,
}

impl Recipe {
    pub fn parse(text: &str) -> serde_json::Result<Self> {
        serde_json::from_str(text)
    }

    pub fn requirements(&self) -> AspectList {
        let mut list = AspectList::new();
        for (tag, amount) in &self.aspects {
            list.add(tag, *amount);
        }
        list
    }
}

pub const AUGMENT_MAX: i32 = 4;

pub fn augment(harden: i32, item: &str) -> Option<Recipe> {
    if !(0..=AUGMENT_MAX).contains(&harden) {
        return None;
    }
    let n = harden + 1;
    Some(Recipe {
        research: "RUNICAUGMENTATION".to_owned(),
        instability: n,
        aspects: BTreeMap::from([
            ("praecantatio".to_owned(), 3 * n),
            ("tutamen".to_owned(), 3 * n),
            ("permutatio".to_owned(), 4 * n),
            ("lucrum".to_owned(), 4 * n),
        ]),
        centre: item.to_owned(),
        components: vec!["minecraft:gold_ingot".to_owned(); n as usize],
        result: ResultStack {
            id: item.to_owned(),
            count: 1,
        },
    })
}

pub fn ring_matches(recipe: &Recipe, ring: &[String], same: impl Fn(&str, &str) -> bool) -> bool {
    if ring.len() != recipe.components.len() {
        return false;
    }
    let mut used = vec![false; ring.len()];
    for want in &recipe.components {
        let found = ring
            .iter()
            .enumerate()
            .position(|(i, item)| !used[i] && same(want, item));
        match found {
            Some(i) => used[i] = true,
            None => return false,
        }
    }
    true
}

pub fn pick<'a>(
    recipes: &'a [Recipe],
    centre: &str,
    ring: &[String],
    same: impl Fn(&str, &str) -> bool,
    researched: impl Fn(&str) -> bool,
) -> Option<&'a Recipe> {
    recipes.iter().find(|recipe| {
        recipe.centre == centre && researched(&recipe.research) && ring_matches(recipe, ring, &same)
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pedestal {
    pub present: bool,
    pub loaded: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Site {
    pub present: bool,
    pub mirror: bool,
}

pub fn symmetry(pedestals: &[(Pedestal, Pedestal)], stabilisers: &[Site]) -> i32 {
    let mut tenths = 0;
    for (here, across) in pedestals {
        if here.present {
            tenths += 20;
            if here.loaded {
                tenths += 10;
            }
        }
        if across.present {
            tenths -= 20;
            if across.loaded && here.loaded {
                tenths -= 10;
            }
        }
    }
    for site in stabilisers {
        if site.present {
            tenths += 1;
            if site.mirror {
                tenths -= 2;
            }
        }
    }
    tenths / 10
}

pub fn instability(recipe: &Recipe, symmetry: i32) -> i32 {
    (recipe.instability + symmetry).max(0)
}

pub fn unstable(level: i32, dice: &mut dyn Dice) -> bool {
    level > 0 && (dice.below(ROLL) as i32) < level
}

pub fn eject_side(dice: &mut dyn Dice) -> usize {
    dice.below(EJECT_SIDES) as usize
}

pub fn check_every(crafting: bool) -> i64 {
    if crafting {
        CHECK_BUSY
    } else {
        CHECK_IDLE
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub result: ResultStack,
    pub owed: Vec<(String, i32)>,
    pub ring: Vec<String>,
    pub instability: i32,
    pub active: bool,
    pub counter: i64,
    #[serde(default)]
    pub augment: bool,
    #[serde(default)]
    pub centre: String,
    #[serde(default)]
    pub sources: Vec<[i32; 3]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Draw(String),
    Consume(String),
    Finish(ResultStack),
}

impl Run {
    pub fn start(recipe: &Recipe, ring: Vec<String>, instability: i32) -> Self {
        Run {
            result: recipe.result.clone(),
            owed: recipe
                .aspects
                .iter()
                .filter(|(_, n)| **n > 0)
                .map(|(tag, n)| (tag.clone(), *n))
                .collect(),
            ring,
            instability,
            active: true,
            counter: 0,
            augment: false,
            centre: recipe.centre.clone(),
            sources: Vec::new(),
        }
    }

    pub fn next(&self) -> Step {
        if let Some((tag, _)) = self.owed.iter().find(|(_, n)| *n > 0) {
            return Step::Draw(tag.clone());
        }
        match self.ring.first() {
            Some(item) => Step::Consume(item.clone()),
            None => Step::Finish(self.result.clone()),
        }
    }

    pub fn paid(&mut self) {
        if let Some((_, n)) = self.owed.iter_mut().find(|(_, n)| *n > 0) {
            *n -= 1;
        }
    }

    pub fn consumed(&mut self) {
        if !self.ring.is_empty() {
            self.ring.remove(0);
        }
    }

}
