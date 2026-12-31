use super::{Bee, Living, Modifier, Sort, World, slot};
use crate::genetics::climate::Temperature;
use crate::genetics::{below, name_of, unit};
use rekkit_core::util::XorShift64;

pub type Memory = [[i32; 3]; 2];

const AIR: [&str; 3] = ["minecraft:air", "minecraft:cave_air", "minecraft:void_air"];
const SNOW: &str = "minecraft:snow";
const REANIMATION: &[(&str, &str)] = &[
    ("minecraft:bone", "minecraft:skeleton"),
    ("minecraft:arrow", "minecraft:skeleton"),
    ("minecraft:rotten_flesh", "minecraft:zombie"),
    ("minecraft:blaze_rod", "minecraft:blaze"),
];
const RESURRECTION: &[(&str, &str)] = &[
    ("minecraft:gunpowder", "minecraft:creeper"),
    ("minecraft:ender_pearl", "minecraft:enderman"),
    ("minecraft:string", "minecraft:spider"),
    ("minecraft:spider_eye", "minecraft:spider"),
    ("minecraft:string", "minecraft:cave_spider"),
    ("minecraft:spider_eye", "minecraft:cave_spider"),
    ("minecraft:ghast_tear", "minecraft:ghast"),
    ("minecraft:dragon_egg", "minecraft:ender_dragon"),
];

pub fn title(effect: &str) -> &'static str {
    match effect {
        "effectAggressive" => "Aggress.",
        "effectHeroic" => "Heroic",
        "effectBeatific" => "Beatific",
        "effectMiasmic" => "Poison",
        "effectMisanthrope" => "Ends",
        "effectGlacial" => "Freezing",
        "effectRadioactive" => "Radioact.",
        "effectCreeper" => "Creeper",
        "effectIgnition" => "Flammable",
        "effectExploration" => "Explorer",
        "effectFestiveEaster" => "Festive",
        "effectSnowing" => "Snow",
        "effectDrunkard" => "Drunkard",
        "effectReanimation" => "Reanimation",
        "effectResurrection" => "Resurrection",
        "effectRepulsion" => "Repulsion",
        "effectFertile" => "Fertile",
        "effectMycophilic" => "Mycophilic",
        _ => "None",
    }
}

fn combinable(effect: &str) -> bool {
    matches!(
        effect,
        "effectCreeper"
            | "effectIgnition"
            | "effectSnowing"
            | "effectRadioactive"
            | "effectReanimation"
            | "effectResurrection"
            | "effectRepulsion"
    )
}

fn pace(effect: &str) -> Option<(i32, bool)> {
    Some(match effect {
        "effectAggressive" | "effectRadioactive" => (40, false),
        "effectHeroic" | "effectReanimation" | "effectResurrection" => (40, true),
        "effectBeatific" | "effectDrunkard" | "effectGlacial" => (200, true),
        "effectMiasmic" | "effectRepulsion" => (100, true),
        "effectMisanthrope" | "effectCreeper" | "effectIgnition" => (20, false),
        "effectSnowing" => (20, true),
        "effectExploration" => (80, true),
        "effectFertile" => (6, true),
        "effectMycophilic" => (10, false),
        _ => return None,
    })
}

pub fn run(
    bee: &Bee,
    memory: &mut Memory,
    world: &mut dyn World,
    modifier: &Modifier,
    troubled: bool,
    rng: &mut XorShift64,
) {
    let first = bee.genome.name(slot::EFFECT);
    let second = name_of(bee.genome.inactive(slot::EFFECT));
    let both = combinable(first) && combinable(second);
    for (effect, memory) in [first, second]
        .into_iter()
        .zip(memory.iter_mut())
        .take(if both { 2 } else { 1 })
    {
        let Some((throttle, needs_work)) = pace(effect) else {
            continue;
        };
        if needs_work && troubled {
            continue;
        }
        memory[0] += 1;
        if memory[0] < throttle {
            continue;
        }
        memory[0] = 0;
        Around::new(bee, world, modifier).act(effect, memory, rng);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Puff {
    Swarm(u32),
    Snow,
    Ember,
    Swirl(u32),
    Pollen,
}

pub const PUFF_EVERY: i64 = 4;
const POLLEN_EVERY: i64 = 100;

fn covered(bee: &Bee, modifier: &Modifier) -> [i32; 3] {
    let territory = bee.genome.area(slot::TERRITORY);
    territory.map(|side| ((side as f32 * modifier.territory) as i32).max(1))
}

pub fn puffs(
    bee: &Bee,
    modifier: &Modifier,
    centre: [f64; 3],
    reach: f64,
    clock: i64,
    rng: &mut XorShift64,
) -> Vec<(Puff, [f64; 3])> {
    if clock % PUFF_EVERY != 0 {
        return Vec::new();
    }
    let [x, y, z] = centre;
    let effect = bee.genome.name(slot::EFFECT);
    let swirl = match effect {
        "effectBeatific" => Some(0xCD_5CAB),
        "effectDrunkard" => Some(0x55_1D4A),
        "effectMiasmic" => Some(0x4E_9331),
        _ => None,
    };
    let top = [x, y + reach + 0.05, z];
    let first = if effect == "effectSnowing" && below(rng, 3) == 0 {
        let area = covered(bee, modifier);
        let at = std::array::from_fn(|i| {
            centre[i].floor() + f64::from(below(rng, area[i]) - area[i] / 2) + 0.5
        });
        (Puff::Snow, at)
    } else if effect == "effectIgnition" && below(rng, 2) == 0 {
        (Puff::Ember, top)
    } else if let Some(colour) = swirl.filter(|_| below(rng, 2) == 0) {
        (Puff::Swirl(colour), top)
    } else {
        let turn = f64::from(unit(rng)) * std::f64::consts::TAU;
        let away = reach * 1.42 + 0.4 * f64::from(unit(rng));
        let rise = reach * (2.0 * f64::from(unit(rng)) - 0.8);
        let at = [x + away * turn.cos(), y + rise, z + away * turn.sin()];
        (Puff::Swarm(bee.species().colours[0]), at)
    };
    let mut all = vec![first];
    if clock % POLLEN_EVERY == 0 {
        let out = reach + 0.1;
        for [dx, dz] in [[out, 0.0], [-out, 0.0], [0.0, out], [0.0, -out]] {
            let rise = 0.375 * f64::from(unit(rng)) - 0.25;
            all.push((Puff::Pollen, [x + dx, y + rise, z + dz]));
        }
    }
    all
}

struct Around<'a> {
    world: &'a mut dyn World,
    at: [i32; 3],

    territory: [i32; 3],

    area: [i32; 3],
}

impl<'a> Around<'a> {
    fn new(bee: &Bee, world: &'a mut dyn World, modifier: &Modifier) -> Self {
        let territory = bee.genome.area(slot::TERRITORY);
        let area = covered(bee, modifier);
        let at = world.pos();
        Self {
            world,
            at,
            territory,
            area,
        }
    }

    fn corners(&self) -> ([f64; 3], [f64; 3]) {
        let low: [i32; 3] = std::array::from_fn(|i| self.at[i] - self.area[i] / 2);
        let high: [i32; 3] = std::array::from_fn(|i| low[i] + self.area[i]);
        (low.map(f64::from), high.map(f64::from))
    }

    fn living(&mut self) -> Vec<Living> {
        let (low, high) = self.corners();
        self.world.living(low, high)
    }

    fn sorted(&mut self, sort: Sort) -> Vec<Living> {
        let mut found = self.living();
        found.retain(|living| living.sort == sort);
        found
    }

    fn point(&self, area: [i32; 3], rng: &mut XorShift64) -> [i32; 3] {
        std::array::from_fn(|i| self.at[i] + below(rng, area[i].max(1)) - area[i] / 2)
    }

    fn cold(&self) -> bool {
        !matches!(
            self.world.climate().0,
            Temperature::Warm | Temperature::Hot | Temperature::Hellish
        )
    }

    fn act(&mut self, effect: &str, memory: &mut [i32; 3], rng: &mut XorShift64) {
        match effect {
            "effectAggressive" => self.sting(None, 4, 1, "bee.aggressive"),
            "effectMisanthrope" => self.sting(Some(Sort::Player), 4, 1, "bee.end"),
            "effectRadioactive" => {
                self.sting(None, 8, 2, "bee.radioactive");
                self.decay(rng);
            }
            "effectHeroic" => {
                for mob in self.sorted(Sort::Monster) {
                    self.world.hurt(mob.id, 2.0, "bee.heroic");
                }
            }
            "effectBeatific" => self.dose("minecraft:regeneration", 100, 1.0, false, rng),
            "effectDrunkard" => self.dose("minecraft:nausea", 100, 1.0, true, rng),
            "effectMiasmic" => self.dose("minecraft:poison", 600, 0.1, true, rng),
            "effectIgnition" => self.ignite(rng),
            "effectCreeper" => self.creeper(memory, rng),
            "effectRepulsion" => {
                for mob in self.sorted(Sort::Monster) {
                    self.world.repel(mob.id);
                }
            }
            "effectExploration" => {
                for player in self.sorted(Sort::Player) {
                    self.world.experience(player.id, 2);
                }
            }
            "effectGlacial" => self.freeze(rng),
            "effectSnowing" => self.snow(rng),
            "effectFertile" => self.hurry(rng),
            "effectMycophilic" => {
                self.fungus(rng);

                if memory[1] >= 6 {
                    for cow in self.sorted(Sort::Cow) {
                        self.world.become_mooshroom(cow.id);
                    }
                    memory[1] = 0;
                } else {
                    memory[1] += 1;
                }
            }
            "effectReanimation" => self.raise(REANIMATION, rng),
            "effectResurrection" => self.raise(RESURRECTION, rng),
            _ => {}
        }
    }

    fn sting(&mut self, only: Option<Sort>, damage: i32, shield: i32, cause: &'static str) {
        for living in self.living() {
            let left = damage - shield * i32::from(living.armour);
            if only.is_none_or(|sort| sort == living.sort) && left > 0 {
                self.world.hurt(living.id, left as f32, cause);
            }
        }
    }

    fn dose(
        &mut self,
        potion: &'static str,
        ticks: i32,
        chance: f32,
        bad: bool,
        rng: &mut XorShift64,
    ) {
        for living in self.living() {
            if unit(rng) >= chance {
                continue;
            }
            let lasts = if !bad {
                if matches!(living.sort, Sort::Monster | Sort::Fiend) {
                    continue;
                }
                ticks
            } else {
                match living.armour {
                    0 => ticks,
                    1 => ticks * 3 / 4,
                    2 => ticks / 2,
                    3 => ticks / 4,
                    _ => continue,
                }
            };
            self.world.potion(living.id, potion, lasts);
        }
    }

    fn ignite(&mut self, rng: &mut XorShift64) {
        for living in self.living() {
            let (chance, seconds) = match living.armour {
                0 => (50, 500),
                1 => (35, 350),
                2 => (20, 200),
                3 => (5, 50),
                _ => continue,
            };
            if below(rng, 1000) < chance {
                self.world.ignite(living.id, seconds);
            }
        }
    }

    fn creeper(&mut self, memory: &mut [i32; 3], rng: &mut XorShift64) {
        if memory[1] > 0 {
            memory[1] -= 1;
            if memory[1] == 0 {
                self.world.explode(self.at.map(f64::from), memory[2] as f32);
            }
            return;
        }
        for player in self.sorted(Sort::Player) {
            let (chance, force) = match player.armour {
                0 => (50, 12),
                1 => (35, 10),
                2 => (20, 8),
                3 => (5, 6),
                _ => (0, 12),
            };
            memory[2] = force;
            if chance > 0 && below(rng, 1000) < chance {
                self.world.sound("minecraft:entity.creeper.primed", 4.0);
                memory[1] = 2;
            }
        }
    }

    fn decay(&mut self, rng: &mut XorShift64) {
        let area = self.territory.map(|side| side * 2);
        for _ in 0..20 {
            let pos = self.point(area, rng);
            let [x, y, z] = pos;
            if y <= self.world.lowest() + 1
                || y >= self.world.highest()
                || (x == self.at[0] && z == self.at[2] && y <= self.at[1])
                || AIR.contains(&self.world.block(pos).as_str())
                || self.world.is_housing(pos)
                || self.world.hardness(pos) < 0.0
            {
                continue;
            }
            self.world.set_block(pos, AIR[0]);
            break;
        }
    }

    fn freeze(&mut self, rng: &mut XorShift64) {
        if !self.cold() {
            return;
        }
        for _ in 0..10 {
            let pos = self.point(self.territory, rng);
            let above = [pos[0], pos[1] + 1, pos[2]];

            if self.world.block(pos) == "minecraft:water"
                && AIR.contains(&self.world.block(above).as_str())
            {
                self.world.set_block(pos, "minecraft:ice");
            }
        }
    }

    fn snow(&mut self, rng: &mut XorShift64) {
        if !self.cold() {
            return;
        }
        let pos = self.point(self.area, rng);
        if !self.world.solid_top([pos[0], pos[1] - 1, pos[2]]) {
            return;
        }

        if self.world.block(pos) == SNOW || self.world.is_replaceable(pos) {
            self.world.set_block(pos, SNOW);
        }
    }

    fn hurry(&mut self, rng: &mut XorShift64) {
        let height = self.area[1] / 2 + 1;
        for _ in 0..5 {
            let [x, _, z] = self.point(self.area, rng);
            let mut column = (self.at[1] - height..=self.at[1] + height).rev();
            if column.any(|y| self.world.hurry([x, y, z])) {
                return;
            }
        }
    }

    fn fungus(&mut self, rng: &mut XorShift64) {
        for _ in 0..10 {
            let pos = self.point(self.area, rng);
            match self.world.block(pos).as_str() {
                "minecraft:grass_block" => {}
                "minecraft:dirt" | "minecraft:coarse_dirt" | "minecraft:podzol"
                    if self.world.open_sky(pos) => {}
                "minecraft:brown_mushroom" => return self.giant(pos, false, rng),
                "minecraft:red_mushroom" => return self.giant(pos, true, rng),
                _ => continue,
            }
            self.world.set_block(pos, "minecraft:mycelium");
            return;
        }
    }

    fn giant(&mut self, [x, y, z]: [i32; 3], red: bool, rng: &mut XorShift64) {
        let height = 4 + below(rng, 3);
        let mut cap = Vec::new();
        for up in if red { height - 3 } else { height }..=height {
            let (reach, most): (i32, i32) = match (red, up == height) {
                (false, _) => (3, 1),
                (true, true) => (1, 2),
                (true, false) => (2, 1),
            };
            for dx in -reach..=reach {
                for dz in -reach..=reach {
                    let edges = i32::from(dx.abs() == reach) + i32::from(dz.abs() == reach);
                    let hollow = red && up < height && edges == 0;
                    if edges <= most && !hollow {
                        cap.push([x + dx, y + up, z + dz]);
                    }
                }
            }
        }
        let stem: Vec<_> = (0..height).map(|up| [x, y + up, z]).collect();
        let rooted = matches!(
            self.world.block([x, y - 1, z]).as_str(),
            "minecraft:dirt"
                | "minecraft:coarse_dirt"
                | "minecraft:podzol"
                | "minecraft:grass_block"
                | "minecraft:mycelium"
        );
        let clear = stem.iter().skip(1).chain(&cap).all(|&pos| {
            let block = self.world.block(pos);
            AIR.contains(&block.as_str()) || block.ends_with("_leaves")
        });
        if !rooted || !clear || y + height >= self.world.highest() {
            return;
        }
        for pos in stem {
            self.world.set_block(pos, "minecraft:mushroom_stem");
        }
        let top = if red {
            "minecraft:red_mushroom_block"
        } else {
            "minecraft:brown_mushroom_block"
        };
        for pos in cap {
            self.world.set_block(pos, top);
        }
    }

    fn raise(&mut self, list: &[(&str, &'static str)], rng: &mut XorShift64) {
        let (low, high) = self.corners();
        for (id, item, at) in self.world.dropped(low, high) {
            let known = || list.iter().filter(|(wanted, _)| *wanted == item);
            let count = known().count() as i32;
            if count == 0 {
                continue;
            }
            let Some((_, mob)) = known().nth(below(rng, count) as usize) else {
                continue;
            };
            if self.world.take_one(id) {
                self.world.spawn(mob, at);
                return;
            }
        }
    }
}
