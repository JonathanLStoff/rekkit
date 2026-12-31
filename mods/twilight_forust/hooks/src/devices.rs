mod anti;
mod builder;

pub use anti::break_speed;

use mod_api::*;
use rekkit_hooks::{Game, Stack, machine};
use std::sync::Mutex;

const VANISHING: &str = "twilight_forust:vanishing_block";
const REAPPEARING: &str = "twilight_forust:reappearing_block";
const LOCKED: &str = "twilight_forust:locked_vanishing_block";
const BUILDER: &str = "twilight_forust:tower_builder";
const ANTI: &str = "twilight_forust:anti_builder";
const BUILT: &str = "twilight_forust:built_tower_block";
const ANTI_BUILT: &str = "twilight_forust:anti_built_block";
const REPLACED: &str = "twilight_forust:tower_translucent_replaced";
const OLD_KEY: &str = "old";
const SNAP_KEY: &str = "snapshot";
const KEY_ITEM: &str = "twilight_forust:tower_key";
const AIR: &str = "minecraft:air";
const CLICK: &str = "minecraft:block.stone_button.click_on";
const UNTIL: &str = "until";
const BUILT_KEY: &str = "built";
const FACING_KEY: &str = "facing";
const VANISH_AT: &str = "vanish_at";
const STOP_KEY: &str = "stopped";
const OWNER_KEY: &str = "owner";
const TIMEOUT_TICKS: i64 = 60;
const REAPPEAR_HOLD: i64 = 100;
const DROP_TICKS: i64 = 60;
const LOCK_REACH: i32 = 2;
const BUILD_LIMIT: i64 = 17;
const BUILD_HALF_BOX: i64 = 16;
const PLAYER_REACH_SQR: f64 = 256.0;
const REVERT_HALF_BOX: i32 = 4;
const NEIGHBOURS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

struct Device;

#[mod_api::horizon_part]
impl BlockPart for Device {}

#[mod_api::horizon_part]
impl BlockEntityPart for Device {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if matches!(
            event.block,
            VANISHING | REAPPEARING | BUILDER | ANTI | ANTI_BUILT | BUILT | REPLACED
        ) {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let pos = event.pos;
        let now = game.game_time();
        match game.native_block(pos).as_str() {
            VANISHING => vanish_tick(&mut game, event, pos, now),
            REAPPEARING => reappear_tick(&mut game, event, pos, now),
            BUILDER => builder::builder_tick(&mut game, event, pos, now),
            ANTI => builder::anti_tick(&mut game, event, pos, now),
            ANTI_BUILT => anti::trigger(&mut game, pos),
            BUILT => builder::built_tick(&mut game, event, pos),
            REPLACED => anti::replaced_tick(&mut game, event, pos),
            _ => {}
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("dark_tower_device")
        .blocks(&[
            "vanishing_block",
            "reappearing_block",
            "locked_vanishing_block",
            "tower_builder",
            "anti_builder",
            "anti_built_block",
            "built_tower_block",
            "tower_translucent_replaced",
        ])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Device) {
        log::error!("twilight_forust dark tower devices: {error:?}");
    }
}

pub fn right_click(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent<'_>) {
    if event.click.hand != Hand::Main {
        return;
    }
    let Some(mut game) =
        Game::new(host).map(|g| g.with_player(event.click.player, event.click.stack))
    else {
        return;
    };
    let pos = event.click.pos;
    let now = game.game_time();
    match game.native_block(pos).as_str() {
        VANISHING | REAPPEARING => {
            if game.native_block_property(pos, "active").as_deref() == Some("true")
                || game.native_block_property(pos, "vanished").as_deref() == Some("true")
            {
                return;
            }
            if let Some(until) = start(&mut game, pos, now) {
                game.native_with_mod_block_entity(pos, |other| {
                    machine::put(&mut other.nbt, UNTIL, &until)
                });
            }
            cancel(event);
        }
        LOCKED => {
            if game.native_block_property(pos, "locked").as_deref() == Some("true") {
                if game.held().is_some_and(|key| key.item == KEY_ITEM) {
                    game.native_set_block_property(pos, "locked", "false");
                    cancel(event);
                }
                return;
            }
            game.set_block(pos, VANISHING);
            if let Some(until) = start(&mut game, pos, now) {
                game.native_with_mod_block_entity(pos, |other| {
                    machine::put(&mut other.nbt, UNTIL, &until)
                });
            }
            cancel(event);
        }
        _ => {}
    }
}

fn cancel(event: &mut RightClickBlockEvent<'_>) {
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

fn mix(pos: [i32; 3], now: i64) -> i64 {
    (i64::from(pos[0]) * 7 + i64::from(pos[1]) * 13 + i64::from(pos[2]) * 31 + now)
        .rem_euclid(1 << 20)
}

fn delay(pos: [i32; 3], now: i64) -> i64 {
    2 + mix(pos, now) % 5
}

fn offset(pos: [i32; 3], d: [i32; 3], k: i32) -> [i32; 3] {
    [pos[0] + d[0] * k, pos[1] + d[1] * k, pos[2] + d[2] * k]
}

pub(super) fn id_of(state: &str) -> &str {
    state.split('[').next().unwrap_or(state)
}

pub(super) fn state_of(game: &Game<'_>, pos: [i32; 3]) -> Option<String> {
    let state = game.level.block_state(&*game.host, pos)?;
    game.host.block_state_string(state)
}

pub(super) fn set_state(game: &mut Game<'_>, pos: [i32; 3], name: &str) -> bool {
    let Some(state) = game.host.block_state_id(name) else {
        return false;
    };
    game.level
        .set_block(
            game.host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}

fn refused(game: &Game<'_>, pos: [i32; 3]) -> bool {
    for dx in -LOCK_REACH..=LOCK_REACH {
        for dy in -LOCK_REACH..=LOCK_REACH {
            for dz in -LOCK_REACH..=LOCK_REACH {
                let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                if game.native_block(at) == LOCKED
                    && game.native_block_property(at, "locked").as_deref() == Some("true")
                {
                    return true;
                }
            }
        }
    }
    false
}

fn start(game: &mut Game<'_>, pos: [i32; 3], now: i64) -> Option<i64> {
    if game.native_block(pos) == VANISHING && refused(game, pos) {
        return None;
    }
    game.native_set_block_property(pos, "active", "true");
    Some(now + delay(pos, now))
}

fn vanish_tick(game: &mut Game<'_>, event: &mut BlockEntityTickEvent<'_>, pos: [i32; 3], now: i64) {
    if game.native_block_property(pos, "active").as_deref() != Some("true") {
        if game.native_neighbor_signal(pos) > 0
            && let Some(until) = start(game, pos, now)
        {
            machine::put(&mut event.entity.nbt, UNTIL, &until);
        }
        return;
    }
    let until: i64 = machine::get(&event.entity.nbt, UNTIL).unwrap_or(0);
    if now >= until {
        consume(game, pos, now);
    }
}

fn consume(game: &mut Game<'_>, pos: [i32; 3], now: i64) {
    game.set_block(pos, AIR);
    for d in NEIGHBOURS {
        wake_neighbour(game, offset(pos, d, 1), now);
    }
}

pub(super) fn wake_neighbour(game: &mut Game<'_>, face: [i32; 3], now: i64) {
    match game.native_block(face).as_str() {
        VANISHING
            if game.native_block_property(face, "active").as_deref() == Some("false")
                && !refused(game, face) =>
        {
            let until = now + delay(face, now);
            game.native_set_block_property(face, "active", "true");
            game.native_with_mod_block_entity(face, |other| {
                machine::put(&mut other.nbt, UNTIL, &until)
            });
        }
        BUILT => {
            game.native_set_block_property(face, "active", "true");
        }
        _ => {}
    }
}

fn reappear_tick(
    game: &mut Game<'_>,
    event: &mut BlockEntityTickEvent<'_>,
    pos: [i32; 3],
    now: i64,
) {
    let until: i64 = machine::get(&event.entity.nbt, UNTIL).unwrap_or(0);
    if game.native_block_property(pos, "vanished").as_deref() == Some("true") {
        if now < until {
            return;
        }
        if living_inside(game, pos) {
            machine::put(&mut event.entity.nbt, UNTIL, &(now + 1));
            return;
        }
        game.native_set_block_property(pos, "vanished", "false");
        game.play_sound(CLICK, centre(pos), 1.0, 1.0);
        return;
    }
    if game.native_block_property(pos, "active").as_deref() == Some("true") {
        if now >= until {
            game.native_set_block_property(pos, "active", "false");
            game.native_set_block_property(pos, "vanished", "true");
            machine::put(&mut event.entity.nbt, UNTIL, &(now + REAPPEAR_HOLD));
        }
        return;
    }
    if game.native_neighbor_signal(pos) > 0
        && let Some(until) = start(game, pos, now)
    {
        machine::put(&mut event.entity.nbt, UNTIL, &until);
    }
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ]
}

fn living_inside(game: &mut Game<'_>, pos: [i32; 3]) -> bool {
    let level = game.level;
    let min = [f64::from(pos[0]), f64::from(pos[1]), f64::from(pos[2])];
    let max = [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0];
    level
        .entities_in(&*game.host, min, max)
        .unwrap_or_default()
        .into_iter()
        .any(|entity| game.host.living(entity).is_some())
}

static HELD: Mutex<Option<([i32; 3], ItemStack)>> = Mutex::new(None);

pub(crate) fn clear() {
    if let Ok(mut slot) = HELD.lock() {
        *slot = None;
    }
}

pub fn break_block(host: &mut dyn ServerHost, event: &BreakBlockEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let pos = event.pos;
    if game.native_block(pos).as_str() != REPLACED {
        return;
    }
    let Some(Some(old)) =
        game.native_with_mod_block_entity(pos, |other| machine::get::<String>(&other.nbt, OLD_KEY))
    else {
        return;
    };
    let stack = Stack {
        item: id_of(&old).into(),
        count: 1,
        damage: 0,
        extra: None,
    };
    let Some(item) = game.engine(&stack) else {
        return;
    };
    if let Ok(mut slot) = HELD.lock() {
        *slot = Some((pos, item));
    }
}

pub fn drops(event: &mut BlockDropsEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Ok(mut slot) = HELD.lock() else {
        return;
    };
    let at = [event.pos.x, event.pos.y, event.pos.z];
    if slot.as_ref().is_none_or(|(pos, _)| *pos != at) {
        return;
    }
    let Some((pos, item)) = slot.take() else {
        return;
    };
    event
        .drops
        .push(ItemDrop::new(item, centre(pos), [0.0, 0.2, 0.0], 10));
}
