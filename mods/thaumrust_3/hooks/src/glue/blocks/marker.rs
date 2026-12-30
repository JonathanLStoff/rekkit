//! Markers: their block entity keeps the list of loaded markers and of what each touches, for the golems.
//!
//! A golem's goal takes [`around`] with its `cx.host()` and asks the functions of `tc::marker`.

use mod_api::*;
use rekkit_hooks::{Game, game::face};
use tc::marker::{
    JAR, Marker, Markers, NAMES, Neighbours, Pos, Role, WATER_NEEDED, color_of, marks_side,
};

static MARKERS: Markers<DimensionKey> = Markers::new();

const WATER: &str = "minecraft:water";

pub fn register(r: &mut dyn Registrar) {
    for name in NAMES {
        let block = r.block_key(&format!("thaumrust_3:{name}"));
        r.block_part(block, MarkerBlock);
    }
    let entity = r.block_entity_type("marker").blocks(&NAMES).build();
    if let Err(error) = r.block_entity_part(&entity, MarkerEntity) {
        log::error!("thaumrust_3:marker: {error:?}");
    }
}

/// `server_stopped`: the next world has markers of its own.
pub fn stopped() {
    MARKERS.clear();
}

/// The markers a golem at `from` may work with, nearest first.
pub fn around(host: &dyn Host, level: LevelRef, from: [f64; 3]) -> Vec<Marker> {
    MARKERS.around(&level.dimension(), from, |pos| {
        // Not loaded: it comes back with its first tick.
        if !level.is_loaded(host, pos) {
            return None;
        }
        color_of(&level.block(host, pos)?.id(host))
    })
}

/// Whether the tank next to a marker holds a bucket of water. A cauldron is no tank here: it had none in the
/// original, and has no block entity.
fn holds_water(game: &mut Game, at: Pos, side: rekkit_core::side::Direction) -> bool {
    let level = game.level;
    for face in [Some(face(side)), None] {
        let Some(tanks) = level.capability(game.host, &FLUIDS, at, face) else {
            continue;
        };
        let count = tanks.size(game.host);
        if count == 0 {
            continue;
        }
        return (0..count).any(|tank| {
            let Some(held) = tanks.resource(game.host, tank) else {
                return false;
            };
            let water = held
                .fluid()
                .key()
                .is_some_and(|key| key.id(&*game.host) == WATER);
            water && u64::from(tanks.amount(game.host, tank)) >= WATER_NEEDED
        });
    }
    false
}

fn role(game: &mut Game, at: Pos, side: rekkit_core::side::Direction) -> Role {
    let block = game.native_block(at);
    let entity = game.host.block_entity(game.level, at).is_some();
    Role {
        container: entity && marks_side(&block, side) && !game.stored(at).is_empty(),
        water: block == WATER || (entity && holds_water(game, at, side)),
        jar: block == JAR,
    }
}

struct MarkerBlock;

#[mod_api::horizon_part]
impl BlockPart for MarkerBlock {
    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        MARKERS.changed([x, y, z]);
    }
}

struct MarkerEntity;

#[mod_api::horizon_part]
impl BlockPart for MarkerEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for MarkerEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // Nothing is saved.
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let dimension = game.level.dimension();
        let pos = event.pos;
        if MARKERS.tick(dimension, pos) {
            let near = Neighbours::look(pos, |at, side| role(&mut game, at, side));
            MARKERS.set(&dimension, pos, near);
        }
    }
}
