//! The philosopher's essence turning one mob into another (`transmuteMob`): one roll picks the
//! mob, the glowstone price is paid, and the mob is replaced at its place.

use mod_api::*;
use rekkit_hooks::Game;

use super::kit;
use super::pay::{self, Coin};

const SNOW_GOLEM: &str = "minecraft:snow_golem";
const IRON_GOLEM: &str = "minecraft:iron_golem";
const SHEEP: &str = "minecraft:sheep";
const SLIME: &str = "minecraft:slime";
/// The iron golem's price: (4 * iron block + carved pumpkin - (2 * snow layer + carved pumpkin))
/// divided as integers by glowstone dust, 9216 / 384.
const GOLEM_GLOWSTONE: u32 = 24;
/// Klein star points per glowstone dust.
const GLOWSTONE_POINTS: i32 = 384;

/// Neutral mobs: each band is the roll under which it applies, for mobs of another kind.
const NEUTRAL: [(u32, &str); 8] = [
    (10, "minecraft:wolf"),
    (30, "minecraft:chicken"),
    (50, "minecraft:cow"),
    (70, "minecraft:pig"),
    (90, SHEEP),
    (94, "minecraft:villager"),
    (97, "minecraft:mooshroom"),
    (100, "minecraft:ocelot"),
];
/// Hostile mobs outside the Nether.
const HOSTILE: [(u32, &str); 7] = [
    (15, "minecraft:creeper"),
    (30, "minecraft:skeleton"),
    (45, "minecraft:spider"),
    (60, "minecraft:zombie"),
    (75, SLIME),
    (90, "minecraft:enderman"),
    (100, "minecraft:cave_spider"),
];
/// Hostile mobs in the Nether.
const HOSTILE_NETHER: [(u32, &str); 4] = [
    (50, "minecraft:zombified_piglin"),
    (80, "minecraft:ghast"),
    (95, "minecraft:magma_cube"),
    (100, "minecraft:blaze"),
];

/// Turns `mob` into another, when the thrower pays for it.
pub fn transmute(game: &mut Game, mob: EntityRef) {
    let roll = kit::roll(game, 100);
    let Some(kind) = mob.kind(&*game.host).map(|k| k.id(&*game.host).to_string()) else {
        return;
    };
    let nether = game.level.dimension() == DimensionKey::NETHER;
    let Some((target, glowstone)) = choose(nether, &kind, roll) else {
        return;
    };
    let ways = [
        Coin::Klein(GLOWSTONE_POINTS * i32::try_from(glowstone).unwrap_or(i32::MAX)),
        Coin::Items("minecraft:glowstone_dust", glowstone),
        Coin::Items("minecraft:gunpowder", 2 * glowstone),
        Coin::Items("minecraft:coal", 6 * glowstone),
        Coin::Items("minecraft:redstone", 12 * glowstone),
        Coin::Items("minecraft:charcoal", 24 * glowstone),
    ];
    if !pay::pay(game, &ways) {
        return;
    }
    let Some(at) = mob.position(&*game.host) else {
        return;
    };
    let dimension = game.level.dimension_id();
    let mut nbt = Compound::default();
    if target == SHEEP {
        let colour = i8::try_from(kit::roll(game, 16)).unwrap_or(0);
        nbt.insert("Color".into(), Tag::Byte(colour));
    }
    if target == SLIME {
        nbt.insert("Size".into(), Tag::Int(1 << kit::roll(game, 3)));
    }
    if game.host.summon(dimension, target, at, nbt).is_some() {
        mob.discard(game.host);
    }
    let pitch = 1.2 / (roll_unit(game) * 0.2 + 0.9);
    kit::sound(game, at, "transmute", 1.0, pitch);
}

/// The mob a roll turns `kind` into, with its glowstone price; None when nothing changes.
fn choose(nether: bool, kind: &str, roll: u32) -> Option<(&'static str, u32)> {
    if kind == SNOW_GOLEM {
        return Some((IRON_GOLEM, GOLEM_GLOWSTONE));
    }
    if kind == IRON_GOLEM {
        return None;
    }
    let hostile = if nether {
        &HOSTILE_NETHER[..]
    } else {
        &HOSTILE[..]
    };
    let bands: &[(u32, &'static str)] = if NEUTRAL.iter().any(|&(_, mob)| mob == kind) {
        &NEUTRAL
    } else if HOSTILE
        .iter()
        .chain(HOSTILE_NETHER.iter())
        .any(|&(_, mob)| mob == kind)
    {
        hostile
    } else {
        return None;
    };
    bands
        .iter()
        .find(|&&(below, mob)| roll < below && mob != kind)
        .map(|&(_, mob)| (mob, 1))
}

/// A uniform value in 0..1, as the other essence and charge sounds draw it.
fn roll_unit(game: &mut Game) -> f32 {
    f32::from(u16::try_from(kit::roll(game, 1000)).unwrap_or(0)) / 1000.0
}
