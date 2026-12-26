// The rubber sapling: it grows on the random-tick odds of the original (spec: 1 in 300 random
// ticks per stage, light 9 or more) into a rubber tree.

use super::rp2;
use super::world::{is_air, offset, set};
use horizon_world::level::LevelAccess;
use rp2::flora::{
    FLAX_AGES, FLAX_RIPE_LOWER, FLAX_UPPER, Near, SaplingTick, TRUNK_LAYERS, flax_tick,
    sapling_tick, tree_can_grow, tree_height,
};
use rp2::ores::Ore;
use rp2::{Direction, XorShift64};

type Game<'a> = super::super::Game<'a>;
type Entity = super::super::ModBlockEntity;
type Stack = super::super::ItemStack;

fn replaceable(block: &str) -> bool {
    is_air(block)
        || block.ends_with("_leaves")
        || matches!(block, "minecraft:snow" | "rustpower_2:rubber_sapling")
}

/// The random numbers of the plant at `pos` this tick, when it is one the game picks.
fn picked(game: &Game, pos: [i32; 3]) -> Option<XorShift64> {
    rp2::flora::random_tick(
        game.world.game_time as i64,
        pos,
        game.level_rules().random_tick_speed,
    )
}

/// The light at `pos`, the sky's by day only.
fn light(game: &Game, pos: [i32; 3]) -> u8 {
    let (block, sky) = game.native_light(pos);
    let sky = if super::power::is_day(game) {
        sky
    } else {
        sky.saturating_sub(11)
    };
    block.max(sky)
}

fn near(game: &Game, pos: [i32; 3]) -> Near {
    Near::new(&game.native_block(pos), |key| {
        game.native_block_property(pos, key)
    })
}

type Level<'a> = super::super::GameLevel<'a>;

/// The block `state`, as a plant looks at it.
pub fn plant_state(level: &Level<'_>, state: super::super::BlockStateId) -> Near {
    match level.registry.state(state) {
        Some(s) => Near::new(&s.name, |key| s.properties.get(key).map(|v| v.to_string())),
        None => Near::new("", |_| None),
    }
}

/// The block `up` blocks above `pos`, as a plant looks at it.
pub fn plant_at(level: &Level<'_>, pos: super::super::BlockPos, up: i32) -> Near {
    let at = super::super::BlockPos::new(pos.x, pos.y + up, pos.z);
    plant_state(level, level.block_state(at))
}

/// Flax grows by the original's rule, and a ripe plant puts out its top once
/// (`BlockCustomCrops`): a top that is broken off does not come back.
pub fn flax(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(stage) = near(game, pos).stage.filter(|&s| s != FLAX_UPPER) else {
        return;
    };
    let above = offset(pos, Direction::Up);
    let key = "top".into();
    if stage == FLAX_RIPE_LOWER {
        if entity.nbt.get(&key).is_none() {
            if is_air(&game.native_block(above)) && set(game, above, rp2::flora::FLAX_CROP_ID) {
                game.native_set_block_property(above, "half", "upper");
                game.native_set_block_property(above, "age", "7");
            }
            entity.nbt.insert(key, horizon_world::nbt::Tag::Int(1));
        }
        return;
    }
    let Some(mut rng) = picked(game, pos) else {
        return;
    };
    let soil = offset(pos, Direction::Down);
    let wet = game.native_block(soil) == "minecraft:farmland"
        && game.native_block_property(soil, "moisture").as_deref() != Some("0");
    let open = is_air(&game.native_block(above));
    let roll = (rng.next_u64() % 30) as u32;
    if let Some(grown) = flax_tick(stage, light(game, above), wet, open, roll) {
        let age = FLAX_AGES[usize::from(grown.new_meta)].to_string();
        game.native_set_block_property(pos, "age", &age);
    }
}

pub fn sapling(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(mut rng) = picked(game, pos) else {
        return;
    };
    let key = "stage".into();
    let stage = match entity.nbt.get(&key) {
        Some(horizon_world::nbt::Tag::Int(v)) => *v as u8,
        _ => 1,
    };
    let above = offset(pos, Direction::Up);
    match sapling_tick(stage, light(game, above), (rng.next_u64() % 300) as u32) {
        SaplingTick::Advance => {
            entity.nbt.insert(key, horizon_world::nbt::Tag::Int(2));
        }
        SaplingTick::GrowTree => grow(game, pos, (rng.next_u64() % 6) as u32),
        SaplingTick::None => {}
    }
}

/// A 3x3 trunk for the bottom layers, one log above, and a canopy round the top.
fn grow(game: &mut Game, pos: [i32; 3], roll: u32) {
    let height = tree_height(roll);
    let (floor, world) = game.native_world_height();
    if !tree_can_grow(pos[1] - floor, height, world) {
        return;
    }
    let [x, y, z] = pos;
    // The column must be clear before anything is placed.
    if (1..height + 2).any(|dy| !replaceable(&game.native_block([x, y + dy, z]))) {
        return;
    }
    let place = |game: &mut Game, at: [i32; 3], block: &str| {
        if replaceable(&game.native_block(at)) {
            set(game, at, block);
        }
    };
    for dy in height - 9..=height + 1 {
        let radius: i32 = match height - dy {
            -1 => 1,
            0 | 1 => 2,
            2..=6 => 4,
            _ => 3,
        };
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx * dx + dz * dz <= radius * radius {
                    place(game, [x + dx, y + dy, z + dz], "rustpower_2:rubber_leaves");
                }
            }
        }
    }
    for dy in 0..height {
        let spread: i32 = i32::from(dy < TRUNK_LAYERS);
        for dx in -spread..=spread {
            for dz in -spread..=spread {
                let at = [x + dx, y + dy, z + dz];
                let block = game.native_block(at);
                if replaceable(&block) {
                    set(game, at, "rustpower_2:rubber_log");
                }
            }
        }
    }
}

/// The experience of a broken ore, unless silk touch brought out the ore itself
/// (`BlockCustomOre.dropBlockAsItemWithChance`).
pub fn ore_experience(game: &mut Game, pos: [i32; 3], table: &str, drops: &[Stack]) {
    let id = table.replace("blocks/", "");
    let Some(ore) = Ore::of(&id).filter(|_| !drops.iter().any(|s| *s.item == *id)) else {
        return;
    };
    use horizon_core::random::RandomSource;
    let mut roll = |n: u32| game.world.random.next_int_bound(n as i32).unwrap_or(0) as u32;
    let amount = ore.experience(&mut roll);
    if amount > 0 {
        game.spawn_orbs(pos.map(|v| f64::from(v) + 0.5), amount);
    }
}
