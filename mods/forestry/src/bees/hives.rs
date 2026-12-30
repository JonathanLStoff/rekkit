//! Wild hives: where they grow and what is in them (`HiveDescription`, `HiveDrop`, `BlockBeehives`).

use super::{Bee, Caste, slot};
use crate::genetics::climate::{Humidity, Temperature};
use crate::genetics::{below, unit};
use rekkit_core::util::XorShift64;

#[derive(Debug, PartialEq)]
pub enum Ground {
    /// Under leaves, with something a block can replace below. The column's top is leaves, and the
    /// hive takes the first place under them.
    Tree,
    /// On top of one of these, at the highest such place under leaves and replaceable blocks.
    Blocks(&'static [&'static str]),
}

/// One of the things a broken hive may hold; `chance` is in percent.
#[derive(Debug)]
pub struct Find {
    chance: i32,
    species: &'static str,
    /// Flies in the rain.
    hardy: bool,
    /// How often its princess is ignoble.
    ignoble: f32,
    comb: &'static str,
}

#[derive(Debug)]
pub struct Hive {
    pub block: &'static str,
    pub species: &'static str,
    /// Percent of chunks that try for one.
    pub chance: f32,
    pub ground: Ground,
    /// Only in the End.
    pub end: bool,
    /// A layer of snow goes on top, if there is air.
    pub snow: bool,
    pub drops: &'static [Find],
}

const fn f(chance: i32, species: &'static str, ignoble: f32, comb: &'static str) -> Find {
    Find {
        chance,
        species,
        hardy: false,
        ignoble,
        comb,
    }
}

const fn hive(
    block: &'static str,
    species: &'static str,
    chance: f32,
    ground: Ground,
    drops: &'static [Find],
) -> Hive {
    Hive {
        block,
        species,
        chance,
        ground,
        end: false,
        snow: false,
        drops,
    }
}

// The original tests a ground block's material, not the block: these are its usual modern ones.
pub const SOIL: &[&str] = &[
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:grass_block",
    "minecraft:mycelium",
];
const DESERT: &[&str] = &[
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:grass_block",
    "minecraft:mycelium",
    "minecraft:sand",
    "minecraft:red_sand",
    "minecraft:gravel",
    "minecraft:sandstone",
    "minecraft:red_sandstone",
    "minecraft:stone",
    "minecraft:terracotta",
];
const SNOWY: &[&str] = &[
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:podzol",
    "minecraft:grass_block",
    "minecraft:mycelium",
    "minecraft:snow_block",
];

#[rustfmt::skip]
pub static HIVES: &[Hive] = &[
    hive("forestry:beehive_forest", "speciesForest", 3.0, Ground::Tree, &[
        f(80, "speciesForest", 0.7, "forestry:honey_comb"),
        Find { hardy: true, ..f(8, "speciesForest", 0.0, "forestry:honey_comb") },
        f(3, "speciesValiant", 0.0, "forestry:honey_comb"),
    ]),
    hive("forestry:beehive_meadows", "speciesMeadows", 1.0, Ground::Blocks(SOIL), &[
        f(80, "speciesMeadows", 0.7, "forestry:honey_comb"),
        f(3, "speciesValiant", 0.0, "forestry:honey_comb"),
    ]),
    hive("forestry:beehive_desert", "speciesModest", 1.0, Ground::Blocks(DESERT), &[
        f(80, "speciesModest", 0.7, "forestry:parched_comb"),
        f(3, "speciesValiant", 0.0, "forestry:parched_comb"),
    ]),
    hive("forestry:beehive_jungle", "speciesTropical", 4.0, Ground::Tree, &[
        f(80, "speciesTropical", 0.7, "forestry:silky_comb"),
        f(3, "speciesValiant", 0.0, "forestry:silky_comb"),
    ]),
    Hive {
        end: true,
        ..hive("forestry:beehive_end", "speciesEnded", 4.0, Ground::Blocks(&["minecraft:end_stone"]), &[
            f(90, "speciesEnded", 0.0, "forestry:mysterious_comb"),
        ])
    },
    Hive {
        snow: true,
        ..hive("forestry:beehive_snow", "speciesWintry", 2.0, Ground::Blocks(SNOWY), &[
            f(80, "speciesWintry", 0.5, "forestry:frozen_comb"),
            f(3, "speciesValiant", 0.0, "forestry:frozen_comb"),
        ])
    },
    hive("forestry:beehive_swamp", "speciesMarshy", 2.0, Ground::Blocks(SOIL), &[
        f(80, "speciesMarshy", 0.4, "forestry:mossy_comb"),
        f(3, "speciesValiant", 0.0, "forestry:mossy_comb"),
    ]),
];

pub enum Drop {
    Bee(Caste, Bee),
    Item(&'static str, u32),
}

impl Find {
    fn bee(&self) -> Bee {
        let mut bee = Bee::of(self.species);
        if self.hardy {
            bee.genome.set(slot::TOLERANT_FLYER, "boolTrue");
        }
        bee
    }
}

/// The first of the finds, in this order, whose own roll comes up.
fn roll<'a>(finds: &[&'a Find], rng: &mut XorShift64) -> Option<&'a Find> {
    finds
        .iter()
        .copied()
        .find(|find| below(rng, 100) < find.chance)
}

/// What a broken wild hive gives: a princess (almost surely), a drone and a comb.
/// The original's finds take no notice of fortune.
pub fn harvest(hive: &Hive, _fortune: i32, rng: &mut XorShift64) -> Vec<Drop> {
    let mut finds: Vec<&Find> = hive.drops.iter().collect();
    for at in (1..finds.len()).rev() {
        finds.swap(at, below(rng, at as i32 + 1) as usize);
    }
    let mut got = Vec::new();
    if let Some(find) = (0..=10).find_map(|_| roll(&finds, rng)) {
        let mut princess = find.bee();
        princess.natural = unit(rng) >= find.ignoble;
        got.push(Drop::Bee(Caste::Princess, princess));
    }
    if let Some(find) = roll(&finds, rng) {
        got.push(Drop::Bee(Caste::Drone, find.bee()));
    }
    if let Some(find) = roll(&finds, rng) {
        got.push(Drop::Item(find.comb, 1));
    }
    got
}

/// Whether a biome of this climate and dimension can have this hive.
pub fn fits(
    hive: &Hive,
    temperature: Temperature,
    humidity: Humidity,
    in_end: bool,
    in_nether: bool,
) -> bool {
    !in_nether && (!hive.end || in_end) && Bee::of(hive.species).stands(temperature, humidity)
}
