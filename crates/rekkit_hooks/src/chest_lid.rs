use crate::Game;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

const CLOSING: i32 = 10;
const STALE: f64 = 200.0;

static LIDS: Mutex<BTreeMap<[i32; 3], (f32, f64)>> = Mutex::new(BTreeMap::new());

fn property<'a>(state: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = state.split_once(name)?;
    rest.strip_prefix('=')?.split([',', ']']).next()
}

fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

pub fn viewers(
    host: &mut dyn ServerHost,
    event: &ModContainerViewersEvent<'_>,
    ours: impl Fn(&str) -> bool,
) {
    let (sound, lid) = match (event.previous, event.viewers) {
        (0, now) if now > 0 => ("minecraft:block.chest.open", "open"),
        (before, 0) if before > 0 => ("minecraft:block.chest.close", "closing"),
        _ => return,
    };
    let Some(level) = host.level(event.dimension) else {
        return;
    };
    let mut game = Game::at(host, level);
    let block = game.native_block(event.pos);
    if !ours(block.as_str()) {
        return;
    }
    let at = event.pos.map(|v| f64::from(v) + 0.5);
    let level = game.level;
    let pitch = level
        .with_random(game.host, |random| random.next_int_bound(10))
        .and_then(Result::ok)
        .map_or(1.0, |n| 0.9 + 0.01 * n as f32);
    game.play_sound(sound, at, 0.5, pitch);
    game.native_set_block_property(event.pos, "lid", lid);
}

pub fn placed(level: &mut dyn LevelWriteHost, event: &OnPlaceEvent, block: BlockKey) {
    if level.state_property(event.state, "lid") == Some("closing") {
        let BlockPos { x, y, z } = event.pos;
        level.schedule_block_tick([x, y, z], block, CLOSING);
    }
}

pub fn ticked(level: &mut dyn LevelWriteHost, event: &TickBlockEvent) {
    let BlockPos { x, y, z } = event.pos;
    let states = level.block_states();
    let shut = (level.state_property(event.state, "lid") == Some("closing"))
        .then(|| event.state.with(&states, "lid", "shut").ok())
        .flatten();
    if let Some(shut) = shut {
        level.set_block(
            [x, y, z],
            shut,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
    }
}

pub fn facing(level: &dyn LevelHost, event: &StateForPlacementEvent<'_>) -> Option<BlockState> {
    let states = level.block_states();
    event
        .state
        .with(&states, "facing", facing_toward(event.context.yaw))
        .ok()
}

pub fn submit(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let state = host.block_state_string(event.state).unwrap_or_default();
    let lid = property(&state, "lid").unwrap_or("shut");
    let Ok(mut lids) = LIDS.lock() else { return };
    if lid == "shut" {
        lids.remove(&event.pos);
        return;
    }
    let now = event.draw.animation_time();
    lids.retain(|_, (_, drawn)| now - *drawn < STALE);
    let (open, drawn) = lids.entry(event.pos).or_insert((0.0, now));
    let step = 0.1 * (now - *drawn).max(0.0) as f32;
    let step = if lid == "open" { step } else { -step };
    (*open, *drawn) = ((*open + step).clamp(0.0, 1.0), now);
    let left = 1.0 - *open;
    let turn = match property(&state, "facing") {
        Some("north") => 180.0,
        Some("west") => -90.0,
        Some("east") => 90.0,
        _ => 0.0,
    };
    let Some(block) = host.block_key(event.block) else {
        return;
    };
    event.draw.push();
    event.draw.rotate_about([0.0, 1.0, 0.0], turn, [0.5; 3]);
    let back = [0.5, 9.0 / 16.0, 1.0 / 16.0];
    let angle = -90.0 * (1.0 - left * left * left);
    event.draw.rotate_about([1.0, 0.0, 0.0], angle, back);
    event
        .draw
        .block(block, &[("facing", "south"), ("lid", "alone")]);
    event.draw.pop();
}
