use crate::network;
use crate::security;
use mod_api::*;
use mrfs::access::Right;
use mrfs::defence::{self, Action};
use rekkit_hooks::Game;

pub const PERIOD: i64 = 20;
const DAMAGE: &str = "mrfs:area_defence";
const HIT_DAMAGE: f32 = 10.0;
const WARNING: &str = "Area defence: you are not authorized in this area.";

pub fn defence_station(game: &mut Game, id: i32, pos: [i32; 3], cells: &[[i32; 3]]) {
    let Some(found) = inside(game, cells) else {
        return;
    };
    for mob in found {
        let Some(living) = game.host.living(mob) else {
            continue;
        };
        let Some(player) = living.player(&*game.host) else {
            continue;
        };
        let uuid = player.uuid();
        if player.is_creative(&*game.host) == Some(true)
            || player.is_spectator(&*game.host) == Some(true)
            || security::may_at(game, pos, id, uuid, Right::Ffb)
        {
            continue;
        }
        let mut at = Game::at(&mut *game.host, game.level).with_player(uuid, None);
        at.native_chat(WARNING);
        player
            .entity()
            .hurt(game.host, DAMAGE, defence::EXPEL_DAMAGE, None, None);
    }
}

pub fn mob_defence(game: &mut Game, pos: [i32; 3], source: Option<i32>, cells: &[[i32; 3]]) {
    let Some(found) = inside(game, cells) else {
        return;
    };
    for mob in found {
        let Some(living) = game.host.living(mob) else {
            continue;
        };
        if living.player(&*game.host).is_some() || living.owner(&*game.host).is_some() {
            continue;
        }
        let Some(kind) = mob.kind(&*game.host).map(|k| k.id(&*game.host)) else {
            continue;
        };
        if !defence::targets(Action::KillHostile, defence::class(&kind)) {
            continue;
        }
        let Some(source) = source else {
            return;
        };
        if pay(game, pos, source, defence::KILL_COST) {
            mob.hurt(game.host, DAMAGE, HIT_DAMAGE, None, None);
        }
    }
}

fn inside(game: &Game, cells: &[[i32; 3]]) -> Option<Vec<EntityRef>> {
    let first = cells.first()?;
    let mut lo = *first;
    let mut hi = *first;
    for c in cells {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(c[axis]);
            hi[axis] = hi[axis].max(c[axis] + 1);
        }
    }
    game.level
        .entities_in(&*game.host, lo.map(f64::from), hi.map(f64::from))
}

fn pay(game: &mut Game, pos: [i32; 3], source: i32, cost: u64) -> bool {
    match network::power(game, pos, source) {
        Some((stored, _)) if stored >= cost => {
            network::take(game, pos, source, cost);
            true
        }
        _ => false,
    }
}
