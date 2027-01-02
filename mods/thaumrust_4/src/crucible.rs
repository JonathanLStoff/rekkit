use crate::aspect::{self, AspectList};
use crate::trees::Dice;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const WATER_CAP: i32 = 1000;
pub const RECIPE_WATER: i32 = 50;
pub const CRAFT_WATER: i32 = 2;
pub const HEAT_MAX: i32 = 200;
pub const BOIL_HEAT: i32 = 150;
pub const TAG_CAP: i32 = 100;
pub const COOLDOWN_DISSOLVE: i64 = -250;
pub const COOLDOWN_TAGS: i64 = -150;
pub const CRAFT_COUNTER: i64 = 100;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResultStack {
    pub id: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recipe {
    pub research: String,
    pub catalyst: String,
    pub aspects: BTreeMap<String, i32>,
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

    pub fn catalyst_matches(&self, item: &str, has_tag: impl Fn(&str, &str) -> bool) -> bool {
        match self.catalyst.strip_prefix('#') {
            Some(tag) => has_tag(item, tag),
            None => self.catalyst == item,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluxKind {
    Gas,
    Goo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FluxPlace {
    pub at: [i32; 3],
    pub kind: FluxKind,
    pub meta: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Above {
    Air,
    Flux { kind: FluxKind, meta: u8 },
    Solid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Flux(FluxPlace),
    Sync,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dissolve {
    Craft(ResultStack),
    Tags,
    Bounce,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Crucible {
    pub water: i32,
    pub heat: i32,
    pub aspects: AspectList,
}

impl Crucible {
    pub fn tags(&self) -> i32 {
        self.aspects.visible_size()
    }

    pub fn heat_step(&mut self, fire: bool, bellows: i32) {
        if fire && self.water > 0 {
            self.heat = (self.heat + 1 + 2 * bellows.max(0)).min(HEAT_MAX);
        } else {
            self.heat = (self.heat - 1).max(0);
        }
    }

    pub fn pick<'a, F, G>(
        &self,
        recipes: &'a [Recipe],
        item: &str,
        has_tag: F,
        researched: G,
    ) -> Option<&'a Recipe>
    where
        F: Fn(&str, &str) -> bool,
        G: Fn(&str) -> bool,
    {
        let mut best: Option<(&Recipe, i32)> = None;
        for recipe in recipes {
            let need = recipe.requirements();
            let weight: i32 = recipe.aspects.values().sum();
            let fits = recipe.catalyst_matches(item, &has_tag)
                && researched(&recipe.research)
                && need.iter().all(|(tag, n)| self.aspects.amount(tag) >= n);
            if !fits {
                continue;
            }
            match best {
                Some((_, w)) if w >= weight => {}
                _ => best = Some((recipe, weight)),
            }
        }
        best.map(|(recipe, _)| recipe)
    }

    pub fn dissolve(
        &mut self,
        recipe: Option<&Recipe>,
        item_tags: &AspectList,
        counter: &mut i64,
    ) -> Dissolve {
        if let Some(recipe) = recipe.filter(|_| self.water >= RECIPE_WATER) {
            for (tag, amount) in &recipe.aspects {
                self.aspects.remove(tag, *amount);
            }
            self.water -= RECIPE_WATER;
            *counter = COOLDOWN_DISSOLVE;
            return Dissolve::Craft(recipe.result.clone());
        }
        if item_tags.is_empty() {
            return Dissolve::Bounce;
        }
        self.aspects.merge(item_tags);
        *counter = COOLDOWN_TAGS;
        Dissolve::Tags
    }

    pub fn tick(&mut self, counter: &mut i64, above: Above, dice: &mut dyn Dice) -> Vec<Effect> {
        *counter += 1;
        let mut out = Vec::new();
        if self.tags() > TAG_CAP && *counter % 5 == 0 {
            out.extend(spill(above, dice).map(Effect::Flux));
        }
        if *counter <= CRAFT_COUNTER || self.heat <= BOIL_HEAT || self.tags() <= 0 {
            return out;
        }
        let names: Vec<String> = self.aspects.iter().map(|(tag, _)| tag.to_owned()).collect();
        if names.is_empty() || self.water < CRAFT_WATER {
            return out;
        }
        *counter = 0;
        let tag = names[dice.below(names.len() as u32) as usize].clone();
        self.water -= CRAFT_WATER;
        self.aspects.remove(&tag, 1);
        match aspect::find(&tag).and_then(|a| a.parts) {
            None => out.extend(spill(above, dice).map(Effect::Flux)),
            Some((a, b)) => {
                let part = if dice.below(2) == 0 { a } else { b };
                self.aspects.add(part, 1);
            }
        }
        out.push(Effect::Sync);
        out
    }

    pub fn remnants(&mut self) -> i32 {
        let spills = self.tags() / 2;
        self.water = 0;
        self.aspects = AspectList::new();
        spills
    }
}

pub fn spill(above: Above, dice: &mut dyn Dice) -> Option<FluxPlace> {
    if dice.below(4) != 0 {
        return None;
    }
    let up = [0, 1, 0];
    match above {
        Above::Air => Some(FluxPlace {
            at: up,
            kind: random_kind(dice),
            meta: 0,
        }),
        Above::Flux { kind, meta } if meta < 7 => Some(FluxPlace {
            at: up,
            kind,
            meta: meta + 1,
        }),
        Above::Flux { .. } | Above::Solid => {
            let at = [
                dice.below(3) as i32 - 1,
                dice.below(3) as i32 - 1,
                dice.below(3) as i32 - 1,
            ];
            Some(FluxPlace {
                at,
                kind: random_kind(dice),
                meta: 0,
            })
        }
    }
}

fn random_kind(dice: &mut dyn Dice) -> FluxKind {
    if dice.below(2) == 0 {
        FluxKind::Gas
    } else {
        FluxKind::Goo
    }
}
