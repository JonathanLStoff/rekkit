//! The empty space a portable hole opens (`TileHole`): keeps the block it replaced and puts it back.

use crate::glue::blocks::warding::enforced;
use crate::glue::config;
use mod_api::*;
use rekkit_hooks::{Game, machine};
use tc::portable_hole::{BLACKLIST, BLOCK, Ground, Hole, blacklisted, walk_through};
use tc::warding::unbreakable;

/// The replaced block in the hole's saved data, as `block_state_nbt` writes it.
const OLD: &str = "old_block";

pub fn register(r: &mut dyn Registrar) {
    let entity = r.block_entity_type("empty_space").blocks(&["empty_space"]);
    let entity = entity.build();
    if let Err(error) = r.block_entity_part(&entity, HoleBlock) {
        log::error!("{BLOCK}: {error:?}");
    }
}

/// What stands at `pos`, for a hole; none where the world has no block to give.
pub fn ground(game: &Game, pos: [i32; 3]) -> Option<Ground> {
    let state = game.level.block_state(&*game.host, pos)?;
    let key = game.level.block(&*game.host, pos)?;
    let block = key.id(&*game.host);
    let states = game.host.block_states();
    let boxless = match states.collision(state) {
        Some(StateCollision::Fixed(boxes) | StateCollision::Contextual(boxes)) => boxes.is_empty(),
        _ => false,
    };
    let listed = &config::current(game.host.config_files()).portable_hole_blacklist;
    Some(Ground {
        air: states.is_air(state)?,
        hole: block == BLOCK,
        blacklisted: blacklisted(
            &block,
            game.host.block_in_tag(key, BLACKLIST) == Some(true),
            listed,
        ),
        unbreakable: unbreakable(&block, enforced(&*game.host), states.destroy_speed(state)?),
        block_entity: states.has_block_entity(state) == Some(true)
            || game.host.block_entity(game.level, pos).is_some(),
        walk_through: walk_through(&block, boxless),
    })
}

/// `ItemPortableHole.createHole`: false when what stands at `pos` may not be replaced.
pub fn create_hole(game: &mut Game, pos: [i32; 3], hole: &Hole) -> bool {
    if !ground(game, pos).is_some_and(Ground::opens) {
        return false;
    }
    let old = game.level.block_state(&*game.host, pos);
    let Some(old) = old.and_then(|state| game.host.block_state_nbt(state)) else {
        return false;
    };
    if !put(game, pos, &named(BLOCK)) {
        return false;
    }
    let kept = game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(OLD.into(), Tag::Compound(old.clone()));
        machine::store(&mut entity.nbt, hole);
    });
    if kept.is_none() {
        // A hole that remembers nothing would leave air for good.
        log::error!("{BLOCK} at {pos:?} has no block entity");
        put(game, pos, &old);
    }
    kept.is_some()
}

fn named(block: &str) -> Compound {
    let mut nbt = Compound::default();
    nbt.insert("Name".into(), Tag::String(block.into()));
    nbt
}

/// Tells the clients only: the original tells no neighbour, so nothing falls, flows or pops off.
fn put(game: &mut Game, pos: [i32; 3], block: &Compound) -> bool {
    let Some(state) = game.host.block_state_from_nbt(block) else {
        log::error!("no such block for the hole at {pos:?}: {block:?}");
        return false;
    };
    let quiet = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
    let set = game.level.set_block(game.host, pos, state, quiet);
    set.unwrap_or(false)
}

struct HoleBlock;

#[mod_api::horizon_part]
impl BlockPart for HoleBlock {}

#[mod_api::horizon_part]
impl BlockEntityPart for HoleBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let mut hole: Hole = machine::load(&event.entity.nbt).unwrap_or_default();
        let step = hole.tick(pos);
        machine::store(&mut event.entity.nbt, &hole);
        if let Some(dig) = step.dig {
            for at in dig.ring {
                create_hole(&mut game, at, &Hole::new(None, 1));
            }
            create_hole(&mut game, dig.next, &Hole::new(Some(dig.side), dig.count));
        }
        if step.close {
            // One placed by a command replaced nothing, and leaves air.
            let old = match event.entity.nbt.get(&OLD.into()) {
                Some(Tag::Compound(old)) => old.clone(),
                _ => named("minecraft:air"),
            };
            put(&mut game, pos, &old);
        }
    }
}
