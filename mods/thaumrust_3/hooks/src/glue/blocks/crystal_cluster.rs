//! The crystal clusters in the game: placing, falling off, and feeding the aura; their sparkles.
//!
//! The side they hang on is the state's `facing`. When they give next is in the entity's `data`, which is not
//! saved: as in the original, a loaded cluster starts anew at a random time.

use std::sync::OnceLock;

use mod_api::*;
use rekkit_core::side::Direction as Side;
use tc::crystal_cluster::{
    BLOCKS, FACING, GIFT, LIMIT, PERIOD, SPARKLE_FRAME_TICKS, SPARKLE_KINDS, SPARKLE_ODDS, centre,
    facing_from_name, facing_name, first_gift, next_gift, sparkle_at, sparkle_color, sparkle_kind,
    support,
};

use crate::glue::aura;
use crate::glue::client::{particle_light, particles};

/// The clusters in the order of `BLOCKS`, for the display tick asks about every block near the player.
static OURS: OnceLock<[BlockKey; 6]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let blocks = BLOCKS.map(|id| r.block_key(id));
    for block in blocks {
        r.block_part(block, Cluster);
    }
    let _ = OURS.set(blocks);
    let names = BLOCKS.map(|id| id.split_once(':').map_or(id, |(_, name)| name));
    let entity = r.block_entity_type("crystal_cluster");
    let entity = entity.blocks(&names).build();
    if let Err(error) = r.block_entity_part(&entity, ClusterEntity) {
        log::error!("crystal clusters: {error:?}");
    }
}

/// `block_animate_tick`: now and then a sparkle in the cluster's colour.
pub fn animate(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let block = event.state.block();
    let ours = OURS.get();
    let Some(cluster) = ours.and_then(|ours| ours.iter().position(|key| *key == block)) else {
        return;
    };
    if event.random.next_int_bound(SPARKLE_ODDS) == Ok(0) {
        sparkle(host, event.pos, 0.0, sparkle_kind(cluster));
    }
}

/// A crystal's sparkle, `rise` blocks higher than the block; no `kind`, any colour. It is always made, where
/// `particle_light::sparkle` leaves some out by the setting; on minimal the engine shows none.
pub fn sparkle(host: &mut dyn ClientHost, pos: [i32; 3], rise: f32, kind: Option<i32>) {
    let kind = kind.unwrap_or_else(|| particles::below(SPARKLE_KINDS));
    let at = sparkle_at(pos, rise, particles::draws());
    let data = sparkle_data(kind, particles::draws());
    particles::add(host, particles::SPARKLE, data, at, [0.0; 3]);
}

/// What the sparkle's provider takes: colour, half size, gravity and the ticks of a sprite.
fn sparkle_data(kind: i32, [scale, r, g, b]: [f32; 4]) -> [f32; 4] {
    [
        particle_light::pack(sparkle_color(kind, [r, g, b])),
        0.1 * particles::base_scale(scale),
        0.0,
        SPARKLE_FRAME_TICKS as f32,
    ]
}

fn side(direction: Direction) -> Side {
    match direction {
        Direction::Down => Side::Down,
        Direction::Up => Side::Up,
        Direction::North => Side::North,
        Direction::South => Side::South,
        Direction::West => Side::West,
        Direction::East => Side::East,
    }
}

fn block_face(side: Side) -> BlockFace {
    match side {
        Side::Down => BlockFace::Down,
        Side::Up => BlockFace::Up,
        Side::North => BlockFace::North,
        Side::South => BlockFace::South,
        Side::West => BlockFace::West,
        Side::East => BlockFace::East,
    }
}

/// Whether a cluster at `pos` that points to `facing` has a solid side behind it; `None` where that is not
/// loaded.
fn holds(level: &(impl LevelHost + ?Sized), pos: BlockPos, facing: Side) -> Option<bool> {
    let BlockPos { x, y, z } = pos;
    let behind = support([x, y, z], facing);
    level.face_sturdy(behind, block_face(facing), SupportType::Full)
}

fn facing_of(level: &(impl LevelHost + ?Sized), state: BlockState) -> Option<Side> {
    facing_from_name(level.state_property(state, FACING)?)
}

struct Cluster;

#[mod_api::horizon_part]
impl BlockPart for Cluster {
    /// It hangs on the side that was clicked, or is not placed at all.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = side(event.context.face);
        if holds(level, event.context.pos, facing) != Some(true) {
            return Some(None);
        }
        let states = level.block_states();
        Some(event.state.with(&states, FACING, facing_name(facing)).ok())
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        holds(level, event.pos, facing_of(level, event.state)?)
    }

    /// Air makes the game break the cluster with its drops.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = event.pos;
        // Asked before it is in the world too: `can_survive` answers for that.
        let placed = level.block_state([x, y, z])?;
        let facing = facing_of(level, event.state)?;
        if placed.block() != event.state.block() || holds(level, event.pos, facing) != Some(false) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }
}

struct ClusterEntity;

#[mod_api::horizon_part]
impl BlockPart for ClusterEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for ClusterEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(now) = level.game_time(&*host) else {
            return;
        };
        let known = event.entity.data.first().copied();
        let due = known.unwrap_or_else(|| {
            let random = level.with_random(host, |random| random.next_int_bound(PERIOD).ok());
            first_gift(now, random.flatten().unwrap_or(0))
        });
        let next = next_gift(now, due);
        if next.is_some() {
            aura::give_vis(host, centre(event.pos), GIFT, Some(LIMIT));
        }
        let next = next.unwrap_or(due);
        if known != Some(next) {
            event.entity.data = vec![next];
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sparkle_hangs_still_and_shows_each_sprite_for_3_ticks() {
        let red = particle_light::pack([0.7, 0.2, 0.2]);
        assert_eq!(sparkle_data(4, [0.0; 4]), [red, 0.1, 0.0, 3.0]);
        assert_eq!(sparkle_data(4, [1.0, 0.0, 0.0, 0.0])[1], 0.2);
    }
}
