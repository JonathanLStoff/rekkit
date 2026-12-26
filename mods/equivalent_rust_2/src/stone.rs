//! Philosopher's stone: what a transmutation turns a block or mob into, the area it reaches and its cooldown, all pure.

use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::emc;

/// Ticks between two uses; the block click and the air click share it.
pub const COOLDOWN_TICKS: i32 = 10;

/// Whether a use may run now.
pub fn ready(cooldown: i32) -> bool {
    cooldown <= 0
}

const AIR: &str = "minecraft:air";
const SNOW: &str = "minecraft:snow";
const DIRT: &str = "minecraft:dirt";
const GRASS: &str = "minecraft:grass_block";
const STONE: &str = "minecraft:stone";
const COBBLESTONE: &str = "minecraft:cobblestone";
const NETHERRACK: &str = "minecraft:netherrack";
const SAND: &str = "minecraft:sand";
const GLASS: &str = "minecraft:glass";
const SANDSTONE: &str = "minecraft:sandstone";
const GRAVEL: &str = "minecraft:gravel";
const DEAD_BUSH: &str = "minecraft:dead_bush";
const SHORT_GRASS: &str = "minecraft:short_grass";
const OAK_SAPLING: &str = "minecraft:oak_sapling";
const SPRUCE_SAPLING: &str = "minecraft:spruce_sapling";
const BIRCH_SAPLING: &str = "minecraft:birch_sapling";
const JUNGLE_SAPLING: &str = "minecraft:jungle_sapling";
const OAK_LOG: &str = "minecraft:oak_log";
const SPRUCE_LOG: &str = "minecraft:spruce_log";
const BIRCH_LOG: &str = "minecraft:birch_log";
const JUNGLE_LOG: &str = "minecraft:jungle_log";
const OAK_LEAVES: &str = "minecraft:oak_leaves";
const SPRUCE_LEAVES: &str = "minecraft:spruce_leaves";
const BIRCH_LEAVES: &str = "minecraft:birch_leaves";
const JUNGLE_LEAVES: &str = "minecraft:jungle_leaves";
const CARVED_PUMPKIN: &str = "minecraft:carved_pumpkin";
const MELON: &str = "minecraft:melon";
const POPPY: &str = "minecraft:poppy";
const DANDELION: &str = "minecraft:dandelion";
const RED_MUSHROOM: &str = "minecraft:red_mushroom";
const BROWN_MUSHROOM: &str = "minecraft:brown_mushroom";
const ICE: &str = "minecraft:ice";
const OBSIDIAN: &str = "minecraft:obsidian";

/// The block a transmutation turns `block` into, or None when it stays. `above` is the id of the block
/// above it and `nether` the world flag (1.2.5 `world.t.d`, true only in the Nether). Cobblestone becomes
/// netherrack in the Nether whatever the sneak; a sapling changes wood type (the 1.2.5 meta bits 0-1).
pub fn transmute(block: &str, sneaking: bool, nether: bool, above: &str) -> Option<&'static str> {
    Some(match block {
        DIRT | GRASS => {
            if sneaking {
                COBBLESTONE
            } else {
                SAND
            }
        }
        NETHERRACK => COBBLESTONE,
        COBBLESTONE if nether => NETHERRACK,
        COBBLESTONE if sneaking => surface(above),
        COBBLESTONE => STONE,
        STONE if sneaking => surface(above),
        STONE => COBBLESTONE,
        SAND if sneaking => COBBLESTONE,
        SAND if above == DEAD_BUSH || above == AIR => GRASS,
        SAND => DIRT,
        GLASS if sneaking => SAND,
        SANDSTONE => GRAVEL,
        GRAVEL => SANDSTONE,
        DEAD_BUSH => SHORT_GRASS,
        SHORT_GRASS => DEAD_BUSH,
        // 1.2.5 DoTransmute: wood 0 -> 1, 1 -> 1, 2 -> 0, 3 -> 1
        OAK_SAPLING => SPRUCE_SAPLING,
        SPRUCE_SAPLING => SPRUCE_SAPLING,
        BIRCH_SAPLING => OAK_SAPLING,
        JUNGLE_SAPLING => SPRUCE_SAPLING,
        CARVED_PUMPKIN => MELON,
        MELON => CARVED_PUMPKIN,
        POPPY => DANDELION,
        DANDELION => POPPY,
        RED_MUSHROOM => BROWN_MUSHROOM,
        BROWN_MUSHROOM => RED_MUSHROOM,
        _ => return None,
    })
}

/// Grass when the block above is air, else dirt.
fn surface(above: &str) -> &'static str {
    if above == AIR {
        GRASS
    } else {
        DIRT
    }
}

/// Which neighbour a transmutation also changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Above,
    Below,
}

/// A second change next to the block: the neighbour becomes `to` when it is `when` (empty: any id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Neighbour {
    pub spot: Spot,
    pub when: &'static str,
    pub to: &'static str,
}

/// The neighbour change of a transmutation, applied by the glue after the block itself.
pub fn neighbour(block: &str, sneaking: bool) -> Option<Neighbour> {
    match (block, sneaking) {
        (DIRT | GRASS, false) => Some(Neighbour {
            spot: Spot::Above,
            when: SHORT_GRASS,
            to: DEAD_BUSH,
        }),
        (SAND, false) => Some(Neighbour {
            spot: Spot::Above,
            when: DEAD_BUSH,
            to: SHORT_GRASS,
        }),
        (DEAD_BUSH, _) => Some(Neighbour {
            spot: Spot::Below,
            when: "",
            to: GRASS,
        }),
        (SHORT_GRASS, _) => Some(Neighbour {
            spot: Spot::Below,
            when: "",
            to: SAND,
        }),
        _ => None,
    }
}

/// Whether a block of the area changes when the origin is `clicked`: the same block (saplings of any wood
/// share one block), or dirt and grass together.
pub fn in_area(clicked: &str, found: &str) -> bool {
    clicked == found
        || (is_earth(clicked) && is_earth(found))
        || (is_sapling(clicked) && is_sapling(found))
}

fn is_earth(id: &str) -> bool {
    id == DIRT || id == GRASS
}

fn is_sapling(id: &str) -> bool {
    matches!(
        id,
        OAK_SAPLING | SPRUCE_SAPLING | BIRCH_SAPLING | JUNGLE_SAPLING
    )
}

/// The tree rule's block: a log or leaves of any of the four woods.
pub fn tree(block: &str) -> Option<&'static str> {
    Some(match block {
        OAK_LOG => SPRUCE_LOG,
        SPRUCE_LOG => BIRCH_LOG,
        BIRCH_LOG | JUNGLE_LOG => OAK_LOG,
        OAK_LEAVES => SPRUCE_LEAVES,
        SPRUCE_LEAVES => BIRCH_LEAVES,
        BIRCH_LEAVES | JUNGLE_LEAVES => OAK_LEAVES,
        _ => return None,
    })
}

/// Whether a block takes the tree rule instead of the area.
pub fn is_tree(block: &str) -> bool {
    tree(block).is_some()
}

/// The transmute mode, cycled by the toggle key; the saved int is 0, 1, 2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Cube,
    Line,
    Panel,
}

impl Mode {
    pub fn next(self) -> Self {
        match self {
            Mode::Cube => Mode::Line,
            Mode::Line => Mode::Panel,
            Mode::Panel => Mode::Cube,
        }
    }
}

/// The clicked block after the snow rule: a click on the top of snow targets the block below it.
pub fn snow_target(clicked: &str, side: Direction, target: [i32; 3]) -> [i32; 3] {
    if clicked == SNOW && side == Direction::Up {
        [target[0], target[1] - 1, target[2]]
    } else {
        target
    }
}

/// The depth axis (0 x, 1 y, 2 z) and its sign of a clicked face: the way the area goes into the block.
fn depth(side: Direction) -> (usize, i32) {
    match side {
        Direction::Down => (1, 1),
        Direction::Up => (1, -1),
        Direction::North => (2, 1),
        Direction::South => (2, -1),
        Direction::West => (0, 1),
        Direction::East => (0, -1),
    }
}

/// The blocks of the area around `center` (the target), in the original's loop order: x, then y, then z.
/// Cube: charge p, lateral -p..p, depth 0..2p. Line: lateral -1..1, depth 0..p*p. Panel: one layer, lateral -p..p.
pub fn area(center: [i32; 3], side: Direction, charge: u8, mode: Mode) -> Vec<[i32; 3]> {
    let p = i32::from(charge);
    let (depth_axis, depth_sign) = depth(side);
    let lateral = if mode == Mode::Line { 1 } else { p };
    let reach = match mode {
        Mode::Cube => 2 * p,
        Mode::Line => p * p,
        Mode::Panel => 0,
    };
    let span = |axis: usize| {
        if axis != depth_axis {
            -lateral..=lateral
        } else if depth_sign > 0 {
            0..=reach
        } else {
            -reach..=0
        }
    };
    cells(center, span(0), span(1), span(2))
}

/// The cube of half-size `charge` around the air click's hit block.
pub fn air_cube(center: [i32; 3], charge: u8) -> Vec<[i32; 3]> {
    let p = i32::from(charge);
    cells(center, -p..=p, -p..=p, -p..=p)
}

fn cells(
    center: [i32; 3],
    xs: std::ops::RangeInclusive<i32>,
    ys: std::ops::RangeInclusive<i32>,
    zs: std::ops::RangeInclusive<i32>,
) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for x in xs {
        for y in ys.clone() {
            for z in zs.clone() {
                out.push([center[0] + x, center[1] + y, center[2] + z]);
            }
        }
    }
    out
}

/// The liquid the air click hit: its material decides the result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Liquid {
    Water,
    Lava,
}

/// The air click's result for a hit liquid: water under air becomes ice, lava of meta 0 under air becomes obsidian.
pub fn air_click(liquid: Liquid, meta: u8, above: &str) -> Option<&'static str> {
    if above != AIR {
        return None;
    }
    match liquid {
        Liquid::Water => Some(ICE),
        Liquid::Lava => (meta == 0).then_some(OBSIDIAN),
    }
}

pub const IRON_GOLEM: &str = "minecraft:iron_golem";
pub const SNOW_GOLEM: &str = "minecraft:snow_golem";
const CREEPER: &str = "minecraft:creeper";
const SKELETON: &str = "minecraft:skeleton";
const SPIDER: &str = "minecraft:spider";
const ZOMBIE: &str = "minecraft:zombie";
const SLIME: &str = "minecraft:slime";
const GHAST: &str = "minecraft:ghast";
const ZOMBIFIED_PIGLIN: &str = "minecraft:zombified_piglin";
const ENDERMAN: &str = "minecraft:enderman";
const CAVE_SPIDER: &str = "minecraft:cave_spider";
const SILVERFISH: &str = "minecraft:silverfish";
const BLAZE: &str = "minecraft:blaze";
const MAGMA_CUBE: &str = "minecraft:magma_cube";
const PIG: &str = "minecraft:pig";
const SHEEP: &str = "minecraft:sheep";
const COW: &str = "minecraft:cow";
const CHICKEN: &str = "minecraft:chicken";
const WOLF: &str = "minecraft:wolf";
const MOOSHROOM: &str = "minecraft:mooshroom";
const VILLAGER: &str = "minecraft:villager";
const OCELOT: &str = "minecraft:ocelot";

/// What the essence does to a mob.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A neutral snow golem becomes an iron golem for this much glowstone.
    IronGolem { glowstone: u32 },
    /// The mob becomes `mob` for one glowstone; `colour` is set on a sheep, `size` on a slime.
    Mob {
        mob: &'static str,
        colour: Option<u8>,
        size: Option<u8>,
    },
}

/// Chance bands (below the limit) and the mob each makes, in order.
const NEUTRAL: [(u32, &str); 8] = [
    (10, WOLF),
    (30, CHICKEN),
    (50, COW),
    (70, PIG),
    (90, SHEEP),
    (94, VILLAGER),
    (97, MOOSHROOM),
    (100, OCELOT),
];
const HOSTILE: [(u32, &str); 7] = [
    (15, CREEPER),
    (30, SKELETON),
    (45, SPIDER),
    (60, ZOMBIE),
    (75, SLIME),
    (90, ENDERMAN),
    (100, CAVE_SPIDER),
];
const HOSTILE_NETHER: [(u32, &str); 4] = [
    (50, ZOMBIFIED_PIGLIN),
    (80, GHAST),
    (95, MAGMA_CUBE),
    (100, BLAZE),
];

/// The glowstone an iron golem costs: (4 iron blocks + pumpkin - (snow + pumpkin)) / glowstone dust, truncated.
fn golem_glowstone() -> Option<u32> {
    let iron = 4 * emc::value("minecraft:iron_block") + emc::value(CARVED_PUMPKIN);
    let snow = 2 * emc::value(SNOW) + emc::value(CARVED_PUMPKIN);
    u32::try_from((iron - snow).checked_div(emc::value("minecraft:glowstone_dust"))?).ok()
}

/// transmuteMob: the essence hits `mob` (its id). `nether` is the world flag, which picks the hostile
/// bands. `roll(n)` gives 0..n; it is called for the chance first, then for a sheep's colour or a slime's size.
pub fn transmute_mob(mob: &str, nether: bool, roll: &mut dyn FnMut(u32) -> u32) -> Option<Outcome> {
    let chance = roll(100);
    if mob == SNOW_GOLEM {
        return Some(Outcome::IronGolem {
            glowstone: golem_glowstone()?,
        });
    }
    if mob == IRON_GOLEM {
        return None;
    }
    let hostile = HOSTILE
        .iter()
        .chain(&HOSTILE_NETHER)
        .any(|band| band.1 == mob)
        || mob == SILVERFISH;
    let bands: &[(u32, &str)] = if NEUTRAL.iter().any(|band| band.1 == mob) {
        &NEUTRAL
    } else if !hostile {
        return None;
    } else if nether {
        &HOSTILE_NETHER
    } else {
        &HOSTILE
    };
    let target = bands
        .iter()
        .find(|&&(limit, target)| chance < limit && target != mob)?
        .1;
    Some(Outcome::Mob {
        mob: target,
        colour: (target == SHEEP).then(|| u8::try_from(roll(16)).unwrap_or(0)),
        size: (target == SLIME).then(|| 1u8 << roll(3).min(2)),
    })
}
