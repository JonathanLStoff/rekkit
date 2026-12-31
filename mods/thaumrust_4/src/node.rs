use crate::aspect::{reduce, AspectList, ASPECTS};
use crate::trees::Dice;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum NodeKind {
    #[default]
    Normal = 0,
    Unstable = 1,
    Dark = 2,
    Tainted = 3,
    Hungry = 4,
    Pure = 5,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum NodeModifier {
    Bright = 0,
    Pale = 1,
    Fading = 2,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Node {
    pub kind: NodeKind,
    pub modifier: Option<NodeModifier>,
    #[serde(with = "pairs")]
    pub aspects: AspectList,
    #[serde(with = "pairs")]
    pub base: AspectList,
    pub count: u32,
    pub wait: u32,
    pub lock: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Vanish,
    EatBlocks { reach: u32, max_hardness: u8 },
    TaintPoint { radius: u32 },
    EerieBiome { radius: u32 },
    MagicalForest { radius: u32 },
    AspectOrb(&'static str),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Biome {
    pub aura: i32,
    pub tag: Option<&'static str>,
    pub taint: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Site {
    pub silverwood: bool,
    pub eerie: bool,
    pub small: bool,
    pub water: i32,
    pub lava: i32,
    pub stone: i32,
    pub foliage: i32,
}

mod pairs {
    use crate::aspect::AspectList;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(list: &AspectList, s: S) -> Result<S::Ok, S::Error> {
        list.iter().collect::<Vec<(&str, i32)>>().serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<AspectList, D::Error> {
        let pairs = Vec::<(String, i32)>::deserialize(d)?;
        let mut out = AspectList::new();
        for (tag, n) in pairs {
            out.add(&tag, n);
        }
        Ok(out)
    }
}

fn chance(dice: &mut dyn Dice, one_in: u32) -> bool {
    dice.below(one_in.max(1)) == 0
}

fn tags(primal: bool) -> Vec<&'static str> {
    ASPECTS
        .iter()
        .filter(|a| a.parts.is_none() == primal)
        .map(|a| a.tag)
        .collect()
}

fn pick(dice: &mut dyn Dice, pool: &[&'static str]) -> &'static str {
    pool[dice.below(pool.len() as u32) as usize]
}

pub fn roll(dice: &mut dyn Dice, biome: Biome, site: Site, rarity: u32) -> Node {
    let mut kind = if site.silverwood {
        NodeKind::Pure
    } else if site.eerie {
        NodeKind::Dark
    } else if chance(dice, rarity) {
        match dice.below(10) {
            0..=2 => NodeKind::Dark,
            3..=5 => NodeKind::Unstable,
            6..=8 => NodeKind::Pure,
            _ => NodeKind::Hungry,
        }
    } else {
        NodeKind::Normal
    };
    let modifier = if chance(dice, (rarity / 2).max(1)) {
        Some(match dice.below(3) {
            0 => NodeModifier::Bright,
            1 => NodeModifier::Pale,
            _ => NodeModifier::Fading,
        })
    } else {
        None
    };

    let mut aura = biome.aura;
    if biome.taint {
        aura = aura * 3 / 2;
        if kind != NodeKind::Pure && chance(dice, 2) {
            kind = NodeKind::Tainted;
            aura = aura * 3 / 2;
        }
    }
    if site.silverwood || site.small {
        aura /= 4;
    }
    let half = aura / 2;
    let total = if half > 0 {
        half + dice.below(half as u32) as i32
    } else {
        0
    };

    let complex = tags(false);
    let primal = tags(true);
    let mut picks = AspectList::new();
    match biome.tag {
        Some(tag) => picks.add(tag, 2),
        None => {
            picks.add(pick(dice, &complex), 1);
            picks.add(pick(dice, &primal), 1);
        }
    }
    for _ in 0..3 {
        if chance(dice, 2) {
            let tag = if chance(dice, rarity) {
                pick(dice, &complex)
            } else {
                pick(dice, &primal)
            };
            picks.add(tag, 1);
        }
    }
    match kind {
        NodeKind::Hungry => {
            picks.add("fames", 2);
            if chance(dice, 2) {
                picks.add("lucrum", 1);
            }
        }
        NodeKind::Pure => picks.add(if chance(dice, 2) { "victus" } else { "ordo" }, 2),
        NodeKind::Dark => {
            for tag in ["mortuus", "exanimis", "perditio", "tenebrae"] {
                if chance(dice, 2) {
                    picks.add(tag, 1);
                }
            }
        }
        _ => {}
    }
    if site.water > 100 {
        picks.add("aqua", 1);
    }
    if site.lava > 100 {
        picks.add("ignis", 1);
        picks.add("terra", 1);
    }
    if site.stone > 500 {
        picks.add("terra", 1);
    }
    if site.foliage > 100 {
        picks.add("herba", 1);
    }

    let entries: Vec<(String, i32)> = picks.iter().map(|(t, n)| (t.to_owned(), n)).collect();
    let weights: Vec<i64> = entries
        .iter()
        .map(|(_, n)| {
            i64::from(if *n == 2 {
                50 + dice.below(25)
            } else {
                25 + dice.below(50)
            })
        })
        .collect();
    let sum: i64 = weights.iter().sum();
    let mut vis = AspectList::new();
    for ((tag, _), w) in entries.iter().zip(&weights) {
        let share = (i64::from(total) * w / sum) as i32;
        if share > 0 {
            vis.add(tag, share);
        }
    }

    Node {
        kind,
        modifier,
        aspects: vis.clone(),
        base: vis,
        count: 0,
        wait: 0,
        lock: 0,
    }
}

impl Node {
    pub fn locked(&self) -> bool {
        self.lock > 0
    }

    pub fn regen_period(&self) -> Option<u32> {
        let base = match self.modifier {
            Some(NodeModifier::Bright) => 400,
            Some(NodeModifier::Pale) => 900,
            Some(NodeModifier::Fading) => return None,
            None => 600,
        };
        Some(match self.lock {
            0 => base,
            1 => base * 2,
            _ => base * 20,
        })
    }

    pub fn step(&mut self, dice: &mut dyn Dice) -> Vec<Effect> {
        let mut out = Vec::new();
        if self.aspects.is_empty() {
            out.push(Effect::Vanish);
            return out;
        }
        self.count = self.count.wrapping_add(1);
        self.wait = self.wait.saturating_sub(1);
        if let Some(period) = self.regen_period() {
            if self.wait == 0 && self.count.is_multiple_of(period) {
                self.refill_one(dice);
            }
        }
        if self.count.is_multiple_of(1200) {
            self.decay(dice);
        }
        let every_50 = self.count.is_multiple_of(50);
        match self.kind {
            NodeKind::Hungry if every_50 => out.push(Effect::EatBlocks {
                reach: 16,
                max_hardness: 5,
            }),
            NodeKind::Tainted if every_50 => out.push(Effect::TaintPoint { radius: 8 }),
            NodeKind::Dark if every_50 => out.push(Effect::EerieBiome { radius: 12 }),
            NodeKind::Pure if every_50 => out.push(Effect::MagicalForest { radius: 8 }),
            NodeKind::Unstable if self.count.is_multiple_of(100) && chance(dice, 2) => {
                self.unstable(dice, &mut out)
            }
            _ => {}
        }
        out
    }

    fn unstable(&mut self, dice: &mut dyn Dice, out: &mut Vec<Effect>) {
        if self.lock == 0 {
            out.push(Effect::AspectOrb(pick(dice, &tags(true))));
        } else if chance(dice, 10_000 / u32::from(self.lock)) {
            self.kind = NodeKind::Normal;
        }
        if self.lock > 0
            && self.modifier == Some(NodeModifier::Fading)
            && chance(dice, 12_500 / u32::from(self.lock))
        {
            self.modifier = Some(NodeModifier::Pale);
        }
    }

    fn refill_one(&mut self, dice: &mut dyn Dice) {
        let short: Vec<String> = self
            .base
            .iter()
            .filter(|(t, b)| self.aspects.amount(t) < *b)
            .map(|(t, _)| t.to_owned())
            .collect();
        if !short.is_empty() {
            let tag = &short[dice.below(short.len() as u32) as usize];
            self.aspects.add(tag, 1);
        }
    }

    fn decay(&mut self, dice: &mut dyn Dice) {
        let starved: Vec<String> = self
            .base
            .iter()
            .filter(|(t, _)| self.aspects.amount(t) == 0)
            .map(|(t, _)| t.to_owned())
            .collect();
        for tag in starved {
            let n = self.base.amount(&tag);
            self.base.add(&tag, if chance(dice, 20) { -n } else { -1 });
        }
        self.base.retain_positive();
        if chance(dice, 5) {
            self.modifier = match self.modifier {
                Some(NodeModifier::Bright) => None,
                None => Some(NodeModifier::Pale),
                Some(NodeModifier::Pale) if chance(dice, 5) => Some(NodeModifier::Fading),
                other => other,
            };
        }
    }

    pub fn catch_up(&mut self, elapsed_ms: u64, dice: &mut dyn Dice) {
        let Some(period) = self.regen_period() else {
            return;
        };
        let interval = u64::from(period) * 75;
        if elapsed_ms <= interval {
            return;
        }
        let total: i32 = self.base.iter().map(|(_, n)| n).sum();
        let refills = (elapsed_ms / interval).min(total.max(0) as u64);
        for _ in 0..refills {
            self.refill_one(dice);
        }
    }

    pub fn wand_draw(
        &mut self,
        dice: &mut dyn Dice,
        tap: i32,
        preserve: bool,
        room: &dyn Fn(&str) -> i32,
    ) -> Option<(String, i32)> {
        let min = i32::from(preserve);
        let eligible: Vec<(String, i32)> = self
            .aspects
            .iter()
            .filter(|(t, n)| *n > min && room(t) > 0)
            .map(|(t, n)| (t.to_owned(), n))
            .collect();
        if eligible.is_empty() {
            return None;
        }
        let (tag, held) = eligible[dice.below(eligible.len() as u32) as usize].clone();
        let mut cap = (1 + tap).min(held);
        if preserve && cap == held {
            cap -= 1;
        }
        let take = cap.min(room(&tag));
        if take <= 0 {
            return None;
        }
        self.aspects.add(&tag, -take);
        self.aspects.retain_positive();
        Some((tag, take))
    }

    fn average(&self) -> i32 {
        let sum: i32 = self
            .aspects
            .iter()
            .chain(self.base.iter())
            .map(|(_, n)| n)
            .sum();
        sum / 2
    }

    pub fn discharge(&mut self, other: &mut Node, dice: &mut dyn Dice) -> bool {
        if self.lock == 1 || other.locked() || other.average() >= self.average() {
            return false;
        }
        let held: Vec<String> = other.aspects.iter().map(|(t, _)| t.to_owned()).collect();
        if held.is_empty() {
            return false;
        }
        let tag = held[dice.below(held.len() as u32) as usize].clone();
        other.aspects.add(&tag, -1);
        other.aspects.retain_positive();
        let have = self.aspects.amount(&tag);
        let b = self.base.amount(&tag);
        if have < b {
            self.aspects.add(&tag, 1);
        } else {
            let shiny =
                self.modifier == Some(NodeModifier::Bright) || self.kind == NodeKind::Hungry;
            let one_in = if shiny { 1 + b * 2 / 3 } else { 1 + b };
            if chance(dice, one_in.max(1) as u32) {
                self.base.add(&tag, 1);
                if self.modifier == Some(NodeModifier::Pale) && chance(dice, 100) {
                    self.modifier = None;
                }
                if chance(dice, 3) {
                    other.base.add(&tag, -1);
                    other.base.retain_positive();
                }
            }
        }
        other.wait = other.regen_period().unwrap_or(0) / 2;
        true
    }

    pub fn energize(&self, dice: &mut dyn Dice) -> AspectList {
        let primal = reduce(&self.base);
        let mut out = AspectList::new();
        for (tag, n) in primal.iter() {
            let scaled = match self.modifier {
                Some(NodeModifier::Bright) => n * 6 / 5,
                Some(NodeModifier::Pale) => n * 4 / 5,
                Some(NodeModifier::Fading) => n / 2,
                None => n,
            };
            let mut amount = f64::from(scaled).sqrt() as i32;
            if self.kind == NodeKind::Unstable {
                amount += dice.below(5) as i32 - 2;
            }
            if amount >= 1 {
                out.add(tag, amount);
            }
        }
        out
    }
}
