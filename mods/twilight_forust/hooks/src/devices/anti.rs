use super::*;
use mod_api::*;
use rekkit_hooks::Game;

pub(super) const ANTI_BUILT_SPEED: f32 = 0.3;

pub(super) fn pop(game: &mut Game<'_>, pos: [i32; 3]) {
    let now = game.game_time();
    game.set_block(pos, AIR);
    for d in NEIGHBOURS {
        super::wake_neighbour(game, offset(pos, d, 1), now);
    }
}

pub(super) fn trigger(game: &mut Game<'_>, pos: [i32; 3]) {
    if game.native_neighbor_signal(pos) > 0 {
        pop(game, pos);
    }
}

pub(super) fn replaced_tick(
    game: &mut Game<'_>,
    event: &mut BlockEntityTickEvent<'_>,
    pos: [i32; 3],
) {
    let Some(owner) = machine::get::<[i32; 3]>(&event.entity.nbt, OWNER_KEY) else {
        return;
    };
    if !game.is_loaded(owner) || game.native_block(owner) == ANTI {
        return;
    }
    let Some(old) = machine::get::<String>(&event.entity.nbt, OLD_KEY) else {
        return;
    };
    set_state(game, pos, &old);
}

pub fn break_speed(host: HostSide, event: &mut PlayerBreakSpeedEvent) {
    let anti = match host {
        HostSide::Server(host) => Game::new(host).is_some_and(|game| {
            let id = game.native_block(event.pos);
            id == ANTI_BUILT || id == REPLACED
        }),
        HostSide::Client(host) => host
            .client_session()
            .client_level()
            .and_then(|level| level.block_state(host, event.pos))
            .is_some_and(|state| {
                let id = state.block().id(host);
                &*id == ANTI_BUILT || &*id == REPLACED
            }),
    };
    if anti {
        event.new_speed *= ANTI_BUILT_SPEED;
    }
}
