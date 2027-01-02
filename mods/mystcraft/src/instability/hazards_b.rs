use super::tuning::{
    EROSION_CHANCE, EXPLOSION_CHANCE, EXPLOSION_POWER, SCORCH_CHANCE, SCORCH_SECONDS_PER_LEVEL,
};
use super::{column, Action, Chunk, EntityEffect, World, AIR};

pub fn erosion(
    chunk: &Chunk,
    world: &dyn World,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    if random(EROSION_CHANCE) != 0 {
        return;
    }
    let (x, z) = column(chunk, random);
    let y = random(128) as i32;
    let pos = [x, y, z];
    let id = world.block(pos);
    if id == AIR || world.has_tile_entity(pos) || world.is_solid(pos) || plant_like(id) {
        return;
    }
    let mut source = None;
    for dx in -1..=1 {
        for dy in 0..=1 {
            for dz in -1..=1 {
                let near = world.block([x + dx, y + dy, z + dz]);
                if source.is_none() && world.is_fluid(near) {
                    source = Some(near.to_string());
                }
            }
        }
    }
    if let Some(block) = source {
        out.push(Action::Place {
            pos,
            block,
            meta: 0,
        });
    }
}

fn plant_like(id: &str) -> bool {
    let id = id.rsplit(':').next().unwrap_or(id);
    [
        "grass", "fern", "flower", "sapling", "mushroom", "vine", "bush", "reeds", "lily_pad",
    ]
    .iter()
    .any(|name| id.ends_with(name) || id.contains("flower"))
}

const CRUMBLE_GEM_AND_DUST: [&str; 6] = [
    "diamond_block",
    "emerald_block",
    "lapis_block",
    "coal_block",
    "redstone_block",
    "glowstone",
];

const CRUMBLE_TAGS: [&str; 3] = ["c:ores", "c:gems", "c:dusts"];

fn crumbles(world: &dyn World, pos: [i32; 3], block: &str) -> bool {
    let id = block.rsplit(':').next().unwrap_or(block);
    id.ends_with("_ore")
        || CRUMBLE_GEM_AND_DUST.contains(&id)
        || CRUMBLE_TAGS.iter().any(|tag| world.tagged(pos, tag))
}

pub fn crumble(
    chunk: &Chunk,
    world: &dyn World,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    if random(2) != 0 {
        return;
    }
    let (x, z) = column(chunk, random);
    let pos = [x, random(128) as i32, z];
    if crumbles(world, pos, world.block(pos)) && !world.has_tile_entity(pos) {
        out.push(Action::Place {
            pos,
            block: "stone".to_string(),
            meta: 0,
        });
    }
}

pub fn explosion(chunk: &Chunk, random: &mut dyn FnMut(u32) -> u32, out: &mut Vec<Action>) {
    if random(EXPLOSION_CHANCE) != 0 {
        return;
    }
    let (x, z) = column(chunk, random);
    let y = random(256) as i32 + 1;
    out.push(Action::Explode {
        pos: [x, y, z],
        power: EXPLOSION_POWER,
        fire: true,
        breaks: true,
    });
}

pub fn scorched(
    level: i32,
    chunk: &Chunk,
    random: &mut dyn FnMut(u32) -> u32,
    out: &mut Vec<Action>,
) {
    if chunk.active && random(SCORCH_CHANCE) == 0 {
        out.push(Action::OnRandomEntity {
            effect: EntityEffect::Ignite {
                seconds: SCORCH_SECONDS_PER_LEVEL * level,
            },
            require_sky: true,
            origin: chunk.origin,
        });
    }
}
