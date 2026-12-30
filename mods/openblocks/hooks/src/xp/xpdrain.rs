//! The XP drain in the world: orbs on it and players in it go into the first tank below.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::base::facing::towards_player;
use ox::xp::liquid_xp::{liquid_to_xp, xp_to_liquid};
use ox::xp::tank::points_in_level;
use ox::xp::xpdrain::{
    Below, cell, find, floor, offered, searches_at, sounds_at, whole_orbs, without,
};
use ox::xp::xpjuice;
use rekkit_hooks::game::Game;

use super::xp_orb_no_fly;

const DRAIN: &str = "openblocks:xpdrain";
const FACING: &str = "facing";

/// The tank a drain has found, and the tick in which the drain last ran.
#[derive(Clone, Copy)]
struct Target {
    pos: [i32; 3],
    ran: i64,
}

/// By dimension and place.
type Targets = HashMap<(String, [i32; 3]), Target>;

/// Never saved: a loaded drain searches again, as the original's does.
static TARGETS: LazyLock<Mutex<Targets>> = LazyLock::new(Mutex::default);

fn targets() -> MutexGuard<'static, Targets> {
    TARGETS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn server_stopped() {
    targets().clear();
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r.block_entity_type("xpdrain").blocks(&["xpdrain"]).build();
    if let Err(error) = r.block_entity_part(&entity, Drain) {
        log::error!("{DRAIN}: {error:?}");
    }
}

struct Drain;

#[mod_api::horizon_part]
impl BlockPart for Drain {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Drain {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        // It saves nothing, so no tick may mark its chunk as changed.
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let now = game.game_time();
        let key = (game.level.dimension_id().to_string(), pos);
        // One that did not run in the last tick was unloaded or is a new drain: it knows nothing.
        let known = targets().remove(&key).filter(|t| t.ran + 1 == now);
        let tank = if searches_at(now) {
            targets().retain(|_, t| t.ran + 1 >= now);
            search(&mut game, pos)
        } else {
            known
                .map(|t| t.pos)
                .filter(|&at| holds_fluids(&mut game, at))
        };
        let Some(tank) = tank else {
            return;
        };
        targets().insert(
            key,
            Target {
                pos: tank,
                ran: now,
            },
        );
        take_orbs(&mut game, pos, tank);
        drain_players(&mut game, pos, tank, now);
    }
}

fn holds_fluids(game: &mut Game, pos: [i32; 3]) -> bool {
    game.host.block_entity(game.level, pos).is_some()
        && game
            .level
            .capability(game.host, &FLUIDS, pos, Some(Direction::Up))
            .is_some()
}

fn search(game: &mut Game, [x, y, z]: [i32; 3]) -> Option<[i32; 3]> {
    let (lowest, _) = game.native_world_height();
    let below = |at: i32| {
        let pos = [x, at, z];
        let Some(state) = game.level.block_state(&*game.host, pos) else {
            return Below::Stops;
        };
        let states = game.host.block_states();
        let air = states.is_air(state) == Some(true);
        let opaque = states.is_solid_render(state) == Some(true);
        let has_entity = !air && game.host.block_entity(game.level, pos).is_some();
        Below::of(
            air,
            has_entity,
            has_entity && holds_fluids(game, pos),
            opaque,
        )
    };
    find(y, lowest, below).map(|at| [x, at, z])
}

/// Fills the tank from above with up to `mb`; what went in, or without `commit` would.
fn fill(game: &mut Game, tank: [i32; 3], mb: u32, commit: bool) -> u32 {
    game.fill_fluid(tank, Direction::Up, xpjuice::ID, mb, commit)
}

fn take_orbs(game: &mut Game, pos: [i32; 3], tank: [i32; 3]) {
    let (low, high) = floor(pos);
    let ratio = settings().features.xp_to_liquid_ratio;
    let dimension = game.level.dimension_id().to_string();
    for orb in game.host.experience_orbs(&dimension, low, high) {
        let mb = xp_to_liquid(u32::try_from(orb.value).unwrap_or(0), ratio);
        // Today's game lets orbs of one value lie as one.
        let room = fill(game, tank, mb.saturating_mul(orb.count), false);
        let taken = whole_orbs(orb.count, mb, room);
        if taken == 0 {
            continue;
        }
        let gone = if taken < orb.count {
            let left = Some(orb.count - taken);
            game.host
                .set_experience_orb(&dimension, orb.id, None, left, None)
        } else {
            let entity = game.host.entity(orb.id);
            entity.is_some_and(|entity| entity.discard(game.host))
        };
        // Gone first, so that no tick can count it twice.
        if gone {
            fill(game, tank, mb * taken, true);
        }
    }
    for (orb, value) in xp_orb_no_fly::inside(game, low, high) {
        let mb = xp_to_liquid(u32::try_from(value).unwrap_or(0), ratio);
        if fill(game, tank, mb, false) == mb && orb.discard(game.host) {
            fill(game, tank, mb, true);
        }
    }
}

fn drain_players(game: &mut Game, pos: [i32; 3], tank: [i32; 3], now: i64) {
    let (low, high) = cell(pos);
    let level = game.level;
    let inside = level
        .entities_in(&*game.host, low, high)
        .unwrap_or_default();
    if inside.is_empty() {
        return;
    }
    let ratio = settings().features.xp_to_liquid_ratio;
    for player in level.online_players(&*game.host).unwrap_or_default() {
        if !inside.contains(&player.entity()) || player.is_spectator(&*game.host) == Some(true) {
            continue;
        }
        let (Some(has), Some(size)) = (
            player.experience(&*game.host),
            player.xp_needed_for_next_level(&*game.host),
        ) else {
            continue;
        };
        let at = u32::try_from(has.level).unwrap_or(0);
        let points = points_in_level(has.progress, u32::try_from(size).unwrap_or(0));
        let wanted = xp_to_liquid(offered(at, points), ratio);
        // Whole points only, so that neither side loses the rest of one.
        let taken = liquid_to_xp(fill(game, tank, wanted, false), ratio);
        if taken == 0 {
            continue;
        }
        let (to, left) = without(at, points, taken);
        let paid = (to == at || player.set_experience_levels(game.host, to as i32))
            && player.set_experience_points(game.host, left as i32);
        if !paid {
            continue;
        }
        fill(game, tank, xp_to_liquid(taken, ratio), true);
        if sounds_at(now) {
            let [a, b] = level
                .with_random(game.host, |random| {
                    std::array::from_fn(|_| random.next_float())
                })
                .unwrap_or([0.5_f32; 2]);
            let middle = pos.map(|c| f64::from(c) + 0.5);
            let pitch = 0.5 * ((a - b) * 0.7 + 1.8);
            game.play_sound("minecraft:entity.experience_orb.pickup", middle, 0.1, pitch);
        }
    }
}
