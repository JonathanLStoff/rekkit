//! The arcane levitator (`TileLifter`): the server measures its range, moves mobs, boats and carts, and pays the
//! vis. A player is moved by their own client, which is told the range.

use std::sync::OnceLock;

use crate::glue::aura;
use crate::glue::client::{particle_light, particles};
use mod_api::*;
use rekkit_hooks::Game;
use tc::arcane_levitator::{
    BLOCK, Bounds, Levitator, Range, Stack, VIS, carried, cushion, is_carried, is_vis_due, lift,
    sparkles,
};

const POWERED: &str = "powered";
/// The range in what the clients are sent; the server saves neither.
const ABOVE: &str = "above";
const BELOW: &str = "below";

static LEVITATOR: OnceLock<BlockKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(BLOCK);
    let _ = LEVITATOR.set(block);
    r.block_part(block, Lifter);
    let entity = r.block_entity_type("arcane_levitator");
    let entity = entity.blocks(&["arcane_levitator"]).build();
    if let Err(error) = r.block_entity_part(&entity, LifterEntity) {
        log::error!("{BLOCK}: {error:?}");
    }
}

fn range_tag(range: Range) -> Compound {
    let mut tag = Compound::default();
    tag.insert(ABOVE.into(), Tag::Int(range.above));
    tag.insert(BELOW.into(), Tag::Int(range.below));
    tag
}

fn sent_range(nbt: &Compound) -> Range {
    let blocks = |key: &str| match nbt.get(&key.into()) {
        Some(Tag::Int(blocks)) => *blocks,
        _ => 0,
    };
    Range {
        above: blocks(ABOVE),
        below: blocks(BELOW),
    }
}

/// Whether a levitator's state on this client says redstone has turned it off.
fn is_off(host: &dyn ClientHost, state: BlockState) -> bool {
    let state = host.block_state_string(state);
    state.is_none_or(|state| state.contains("powered=true"))
}

/// The levitators next to this one that lengthen its range.
fn stack(game: &Game<'_>, [x, y, z]: [i32; 3]) -> Stack {
    Stack::count(|dy| {
        let at = [x, y + dy, z];
        let state = game.level.block_state(&*game.host, at);
        state.map(|state| state.block()) == LEVITATOR.get().copied()
            && !game.level.has_neighbor_signal(&*game.host, at)
    })
}

fn measure(game: &Game<'_>, stack: Stack, [x, y, z]: [i32; 3]) -> Range {
    let states = game.host.block_states();
    let at = |dy| game.level.block_state(&*game.host, [x, y + dy, z]);
    Range::measure(
        stack,
        |dy| at(dy).and_then(|state| states.is_solid_render(state)) == Some(true),
        |dy| at(dy).map(|state| state.block()) == LEVITATOR.get().copied(),
    )
}

/// Moves what is in one column and returns how many that were.
fn carry(game: &mut Game<'_>, column: Option<Bounds>, speed: fn(f64) -> f64) -> i32 {
    let Some([low, high]) = column else {
        return 0;
    };
    let mut bodies = 0;
    let inside = game.level.entities_in(&*game.host, low, high);
    for entity in inside.unwrap_or_default() {
        let Some(kind) = entity.kind(&*game.host) else {
            continue;
        };
        let living = game.host.living(entity);
        if entity.is_alive(&*game.host) == Some(false)
            || !is_carried(&kind.id(&*game.host).to_string(), living.is_some())
        {
            continue;
        }
        if let Some(player) = living.and_then(|living| living.player(&*game.host)) {
            if player.is_spectator(&*game.host) == Some(true) {
                continue;
            }
            // Their client moves them; here they do not fall, and are not taken for a flying cheat.
            player.hold_up(game.host);
        } else if let Some([x, up, z]) = entity.velocity(&*game.host) {
            let next = speed(up);
            if next != up {
                entity.set_velocity(game.host, [x, next, z]);
            }
            entity.reset_fall_distance(game.host);
        }
        bodies += 1;
    }
    bodies
}

/// `block_animate_tick`: sparkles above and below, while it reaches there.
pub fn animate(host: &mut dyn ClientHost, event: &BlockAnimateTickEvent<'_>) {
    if LEVITATOR.get() != Some(&event.state.block()) || is_off(host, event.state) {
        return;
    }
    let level = host.level(host.dimension());
    let entity = level.and_then(|level| host.block_entity(level, event.pos));
    let Some(nbt) = entity.and_then(|entity| entity.data(&*host)) else {
        return;
    };
    let made = sparkles(event.pos, sent_range(&nbt), particles::draws());
    for (at, kind, gravity) in made.into_iter().flatten() {
        particle_light::sparkle(host, at, 1.0, kind, gravity);
    }
}

struct Lifter;

#[mod_api::horizon_part]
impl BlockPart for Lifter {
    /// Dust turns to its four sides (`canConnectRedstone`), so that it powers the levitator.
    fn should_redstone_wire_connect_to(
        &self,
        _: &dyn LevelHost,
        event: &mut ShouldRedstoneWireConnectToEvent,
    ) {
        event.connected = event.direction.is_some();
    }
}

struct LifterEntity;

#[mod_api::horizon_part]
impl BlockPart for LifterEntity {}

#[mod_api::horizon_part]
impl BlockEntityPart for LifterEntity {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let before = Levitator::from_data(&event.entity.data);
        let mut now = before;

        // The low bits are enough to measure a wait.
        let time = game.game_time() as i32;
        let stack = stack(&game, pos);
        if now.must_measure(time, stack) {
            let range = measure(&game, stack, pos);
            now.measured(time, stack, range);
        }

        let off = game.level.has_neighbor_signal(&*game.host, pos);
        let shown = if off { "true" } else { "false" };
        if game.native_block_property(pos, POWERED).as_deref() != Some(shown) {
            game.native_set_block_property(pos, POWERED, shown);
        }
        if !off {
            let bodies = carry(&mut game, now.range.lifts(pos), lift)
                + carry(&mut game, now.range.cushions(pos), cushion);
            if is_vis_due(&mut now.cost, bodies) {
                // Without a node that has it, it works all the same.
                aura::draw_vis(game.host, pos.map(f64::from), VIS, true);
            }
        }

        if now != before {
            *event.reply = BlockEntityTickReply::Changed;
            event.entity.data = now.to_data();
        }
        if now.range != before.range {
            game.sync(pos);
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(range_tag(Levitator::from_data(&event.entity.data).range))
    }

    /// This client's own player: the server cannot set their speed.
    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        let Some(player) = host.local_player() else {
            return;
        };
        let entity = player.entity();
        let Some(body) = entity.bounding_box(&*host) else {
            return;
        };
        let Some([x, up, z]) = entity.velocity(&*host) else {
            return;
        };
        let range = sent_range(&event.entity.nbt);
        let Some(next) = carried(range, event.pos, body, up) else {
            return;
        };
        if is_off(host, event.state) {
            return;
        }
        if next != up {
            host.set_local_player_velocity([x, next, z]);
        }
        host.reset_local_fall_distance();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clients_read_the_range_they_are_sent() {
        let range = Range {
            above: 20,
            below: 7,
        };
        assert_eq!(sent_range(&range_tag(range)), range);
        assert_eq!(sent_range(&Compound::default()), Range::default());
    }
}
