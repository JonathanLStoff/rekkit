use super::*;
use mod_api::*;
use rekkit_hooks::{Game, machine};

fn toward_player(game: &mut Game<'_>, pos: [i32; 3]) -> Option<usize> {
    let level = game.level;
    let here = centre(pos);
    let mut best: Option<([f64; 3], f64)> = None;
    for player in level.online_players(&*game.host).unwrap_or_default() {
        let Some(at) = player.entity().position(&*game.host) else {
            continue;
        };
        let d: f64 = (0..3).map(|i| (at[i] - here[i]).powi(2)).sum();
        if d <= PLAYER_REACH_SQR && best.is_none_or(|(_, b)| d < b) {
            best = Some((at, d));
        }
    }
    let (at, _) = best?;
    let delta: [f64; 3] = std::array::from_fn(|i| at[i] - here[i]);
    let mut axis = 0;
    for i in 1..3 {
        if delta[i].abs() > delta[axis].abs() {
            axis = i;
        }
    }
    Some(axis * 2 + usize::from(delta[axis] < 0.0))
}

pub(super) fn builder_tick(
    game: &mut Game<'_>,
    event: &mut BlockEntityTickEvent<'_>,
    pos: [i32; 3],
    now: i64,
) {
    let mut built: i64 = machine::get(&event.entity.nbt, BUILT_KEY).unwrap_or(0);
    let mut stopped: i64 = machine::get(&event.entity.nbt, STOP_KEY).unwrap_or(0);
    if game.native_neighbor_signal(pos) <= 0 {
        game.native_set_block_property(pos, "state", "idle");
        if stopped != 0 {
            stopped = 0;
            machine::put(&mut event.entity.nbt, STOP_KEY, &stopped);
        }
        if built == 0 {
            return;
        }
        let mut vanish_at: i64 = machine::get(&event.entity.nbt, VANISH_AT).unwrap_or(0);
        if vanish_at == 0 {
            vanish_at = now + DROP_TICKS;
            machine::put(&mut event.entity.nbt, VANISH_AT, &vanish_at);
        }
        if now >= vanish_at {
            let facing: usize = machine::get(&event.entity.nbt, FACING_KEY).unwrap_or(0);
            for k in 1..=built as i32 {
                let at = offset(pos, NEIGHBOURS[facing], k);
                if game.native_block(at) == BUILT {
                    game.set_block(at, AIR);
                }
            }
            built = 0;
            machine::put(&mut event.entity.nbt, BUILT_KEY, &built);
            machine::put(&mut event.entity.nbt, VANISH_AT, &0i64);
        }
        return;
    }
    machine::put(&mut event.entity.nbt, VANISH_AT, &0i64);
    if game.native_block_property(pos, "state").as_deref() == Some("timeout") {
        return;
    }
    if stopped != 0 && now >= stopped + TIMEOUT_TICKS {
        game.native_set_block_property(pos, "state", "timeout");
        return;
    }
    game.native_set_block_property(pos, "state", "active");
    if now % 10 != 0 {
        return;
    }
    let facing: usize = if built == 0 {
        match toward_player(game, pos) {
            Some(facing) => facing,
            None => {
                game.native_set_block_property(pos, "state", "idle");
                return;
            }
        }
    } else {
        machine::get(&event.entity.nbt, FACING_KEY).unwrap_or(0)
    };
    let step = built + 1;
    let at = offset(pos, NEIGHBOURS[facing], step as i32);
    let open = step <= BUILD_HALF_BOX && built < BUILD_LIMIT && game.native_block(at) == AIR;
    if open {
        game.set_block(at, BUILT);
        game.native_set_block_property(at, "active", "true");
        game.native_with_mod_block_entity(at, |other| {
            machine::put(&mut other.nbt, OWNER_KEY, &pos)
        });
        built += 1;
        machine::put(&mut event.entity.nbt, BUILT_KEY, &built);
        machine::put(&mut event.entity.nbt, FACING_KEY, &facing);
    }
    if (!open || built >= BUILD_LIMIT) && stopped == 0 {
        stopped = now;
        machine::put(&mut event.entity.nbt, STOP_KEY, &stopped);
    }
}

pub(super) fn built_tick(game: &mut Game<'_>, event: &mut BlockEntityTickEvent<'_>, pos: [i32; 3]) {
    let Some(owner) = machine::get::<[i32; 3]>(&event.entity.nbt, OWNER_KEY) else {
        return;
    };
    if game.is_loaded(owner) && game.native_block(owner) != BUILDER {
        game.set_block(pos, AIR);
    }
}

fn cells(pos: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (-REVERT_HALF_BOX..=REVERT_HALF_BOX).flat_map(move |dx| {
        (-REVERT_HALF_BOX..=REVERT_HALF_BOX).flat_map(move |dy| {
            (-REVERT_HALF_BOX..=REVERT_HALF_BOX)
                .map(move |dz| [pos[0] + dx, pos[1] + dy, pos[2] + dz])
        })
    })
}

fn is_device(id: &str) -> bool {
    matches!(id, VANISHING | REAPPEARING | LOCKED | BUILDER | ANTI)
}

fn tracked(game: &Game<'_>, at: [i32; 3]) -> String {
    if !game.is_loaded(at) || game.host.block_entity(game.level, at).is_some() {
        return String::new();
    }
    state_of(game, at).unwrap_or_default()
}

fn restorable(game: &Game<'_>, at: [i32; 3], now: &str, base: &str) -> bool {
    let (now_id, base_id) = (id_of(now), id_of(base));
    let wall = |id: &str| id == BUILT || id == ANTI_BUILT || id == REPLACED;
    let guarded = |id: &str| id.contains("bedrock") || id.contains("portal");
    if is_device(now_id)
        || is_device(base_id)
        || guarded(now_id)
        || guarded(base_id)
        || game.host.block_entity(game.level, at).is_some()
    {
        return false;
    }
    if now_id == AIR && base_id != AIR {
        return false;
    }
    if (wall(now_id) || wall(base_id)) && now_id != ANTI_BUILT && base_id != ANTI_BUILT {
        return false;
    }
    true
}

pub(super) fn anti_tick(
    game: &mut Game<'_>,
    event: &mut BlockEntityTickEvent<'_>,
    pos: [i32; 3],
    now: i64,
) {
    if toward_player(game, pos).is_none() {
        machine::put(&mut event.entity.nbt, SNAP_KEY, &Vec::<String>::new());
        return;
    }
    let mut snap: Vec<String> = machine::get(&event.entity.nbt, SNAP_KEY).unwrap_or_default();
    if snap.is_empty() {
        snap = cells(pos).map(|at| tracked(game, at)).collect();
        machine::put(&mut event.entity.nbt, SNAP_KEY, &snap);
        return;
    }
    if now % 20 != 0 {
        return;
    }
    let mut dirty = false;
    for (i, at) in cells(pos).enumerate() {
        if snap[i].is_empty() || !game.is_loaded(at) {
            continue;
        }
        let Some(current) = state_of(game, at) else {
            continue;
        };
        if current == snap[i] || mix(at, now / 20) % 10 != 0 {
            continue;
        }
        if restorable(game, at, &current, &snap[i]) {
            let old = snap[i].clone();
            if id_of(&old) == AIR {
                game.set_block(at, AIR);
            } else {
                game.set_block(at, REPLACED);
                game.native_with_mod_block_entity(at, |other| {
                    machine::put(&mut other.nbt, OLD_KEY, &old);
                    machine::put(&mut other.nbt, OWNER_KEY, &pos);
                });
            }
        }
        let after = state_of(game, at).unwrap_or_default();
        if after != snap[i] {
            snap[i] = after;
            dirty = true;
        }
    }
    if dirty {
        machine::put(&mut event.entity.nbt, SNAP_KEY, &snap);
    }
}
