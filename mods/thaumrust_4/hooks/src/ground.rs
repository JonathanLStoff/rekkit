use crate::plants::{ID, id_at};
use mod_api::*;
use std::sync::OnceLock;

const CLUSTERS: [&str; 7] = [
    "air_crystal_cluster",
    "earth_crystal_cluster",
    "entropy_crystal_cluster",
    "fire_crystal_cluster",
    "order_crystal_cluster",
    "water_crystal_cluster",
    "mixed_crystal_cluster",
];

const CANDLES: [&str; 16] = [
    "white_tallow_candle",
    "orange_tallow_candle",
    "magenta_tallow_candle",
    "light_blue_tallow_candle",
    "yellow_tallow_candle",
    "lime_tallow_candle",
    "pink_tallow_candle",
    "gray_tallow_candle",
    "light_gray_tallow_candle",
    "cyan_tallow_candle",
    "purple_tallow_candle",
    "blue_tallow_candle",
    "brown_tallow_candle",
    "green_tallow_candle",
    "red_tallow_candle",
    "black_tallow_candle",
];

pub fn is_support(id: &str) -> bool {
    !id.is_empty()
        && !matches!(
            id,
            "minecraft:air"
                | "minecraft:cave_air"
                | "minecraft:void_air"
                | "minecraft:water"
                | "minecraft:lava"
        )
}

pub struct Cluster;

#[mod_api::horizon_part]
impl BlockPart for Cluster {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        let faces = [
            [x + 1, y, z],
            [x - 1, y, z],
            [x, y + 1, z],
            [x, y - 1, z],
            [x, y, z + 1],
            [x, y, z - 1],
        ];
        Some(faces.into_iter().any(|pos| is_support(id_at(level, pos))))
    }
}

pub struct Candle;

#[mod_api::horizon_part]
impl BlockPart for Candle {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        Some(is_support(id_at(level, [x, y - 1, z])))
    }
}

pub struct Fetter(pub BlockKey);

#[mod_api::horizon_part]
impl BlockPart for Fetter {
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        level.schedule_block_tick([x, y, z], self.0, 1);
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let active = level.has_neighbor_signal(pos);
        level.set_block_property(pos, "active", &active.to_string(), 3);
        Flow::Continue
    }
}

static PARTICLES: OnceLock<[ParticleKey; 3]> = OnceLock::new();
static KINDS: OnceLock<Vec<(BlockState, u8)>> = OnceLock::new();

fn kind_of(host: &dyn ClientHost, state: BlockState) -> u8 {
    let table = KINDS.get_or_init(|| {
        let named = CANDLES
            .iter()
            .map(|name| (*name, 1))
            .chain(CLUSTERS.iter().map(|name| (*name, 2)))
            .chain([("vishroom", 3), ("shimmerleaf", 3)]);
        named
            .filter_map(|(name, kind)| {
                let key = host.block_key(&format!("{ID}:{name}"))?;
                Some((host.block_state_default(key)?, kind))
            })
            .collect()
    });
    table
        .iter()
        .find(|(own, _)| *own == state)
        .map_or(0, |(_, kind)| *kind)
}

pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(&[flame, smoke, sparkle]) = PARTICLES.get() else {
        return;
    };
    let kind = kind_of(host, event.state);
    let [x, y, z] = event.pos.map(f64::from);
    match kind {
        1 => {
            let at = [x + 0.5, y + 0.9, z + 0.5];
            host.add_particle(&ParticleOptions::simple(flame), at, [0.0; 3]);
            host.add_particle(&ParticleOptions::simple(smoke), at, [0.0, 0.02, 0.0]);
        }
        2 if matches!(event.random.next_int_bound(4), Ok(0)) => {
            let at = [x + 0.5, y + 0.5, z + 0.5];
            host.add_particle(&ParticleOptions::simple(sparkle), at, [0.0; 3]);
        }
        3 if matches!(event.random.next_int_bound(8), Ok(0)) => {
            let at = [x + 0.5, y + 0.6, z + 0.5];
            host.add_particle(&ParticleOptions::simple(sparkle), at, [0.0; 3]);
        }
        _ => {}
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    let _ = PARTICLES.set([
        registrar.particle_key("minecraft:flame"),
        registrar.particle_key("minecraft:smoke"),
        registrar.particle_key("minecraft:end_rod"),
    ]);
    for name in CLUSTERS {
        let block = registrar.block_key(&format!("{ID}:{name}"));
        registrar.block_part(block, Cluster);
    }
    for name in CANDLES {
        let block = registrar.block_key(&format!("{ID}:{name}"));
        registrar.block_part(block, Candle);
    }
    let fetter = registrar.block_key(&format!("{ID}:golem_fetter"));
    registrar.block_part(fetter, Fetter(fetter));
}
