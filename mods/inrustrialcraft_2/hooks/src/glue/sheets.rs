//! The rubber sheet (`BlockRubberSheet`), which throws back who falls on it, and the resin sheet
//! (`BlockResin`), which holds who walks in it.

use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const RUBBER: &str = "inrustrialcraft_2:rubber_sheet";
const RESIN: &str = "inrustrialcraft_2:resin_sheet";
const ASIDE: [[i32; 3]; 4] = [[-1, 0, 0], [1, 0, 0], [0, 0, -1], [0, 0, 1]];
/// Longest row of sheets looked along; the original has no end to it.
const ROW: i32 = 64;

/// Whether this client's player holds the jump key.
static JUMPS: AtomicBool = AtomicBool::new(false);

/// The sheets too weak for who stepped on them.
static TORN: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let rubber = r.block_key(RUBBER);
    r.block_part(rubber, Rubber);
    let resin = r.block_key(RESIN);
    r.block_part(resin, Resin);
}

pub fn keys(host: &dyn ClientHost) {
    let jump = host.mapping("key.jump").ok().flatten();
    JUMPS.store(jump.is_some_and(|key| key.down), Ordering::Relaxed);
}

pub fn tick(host: &mut dyn ServerHost) {
    let torn = TORN.lock().map(|mut all| std::mem::take(&mut *all));
    for (dimension, pos) in torn.unwrap_or_default() {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let mut game = Game::at(host, level);
        if game.native_block(pos) == RUBBER {
            game.set_block(pos, "minecraft:air");
        }
    }
}

fn beside([x, y, z]: [i32; 3], [dx, dy, dz]: [i32; 3], far: i32) -> [i32; 3] {
    [x + dx * far, y + dy * far, z + dz * far]
}

fn solid(level: &(impl LevelHost + ?Sized), pos: [i32; 3]) -> bool {
    let state = level.block_state(pos);
    state.and_then(|state| level.block_states().is_solid_render(state)) == Some(true)
}

fn is_rubber(level: &(impl LevelHost + ?Sized), pos: [i32; 3]) -> bool {
    let states = level.block_states();
    let state = level.block_state(pos);
    state.is_some_and(|state| BlockMetadata::name(&states, state.block()).ok() == Some(RUBBER))
}

/// Whether the row of sheets from `pos` towards `side` ends at, or lies on, something solid.
fn anchored(level: &(impl LevelHost + ?Sized), pos: [i32; 3], side: [i32; 3]) -> bool {
    for far in 0..ROW {
        let at = beside(pos, side, far);
        if solid(level, at) {
            return true;
        }
        if !is_rubber(level, at) {
            return false;
        }
        if solid(level, beside(at, [0, -1, 0], 1)) {
            return true;
        }
    }
    false
}

struct Rubber;

#[mod_api::horizon_part]
impl BlockPart for Rubber {
    /// It hangs on a solid block or another sheet at one of its sides, whatever is below it.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let holds = |side: &[i32; 3]| {
            let at = beside(pos, *side, 1);
            solid(level, at) || is_rubber(level, at)
        };
        Some(ASIDE.iter().any(holds))
    }

    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(who) = level.swept_entity() else {
            return;
        };
        if solid(level, beside(pos, [0, -1, 0], 1)) {
            return;
        }
        let [west, east, north, south] = ASIDE;
        let across = |a, b| anchored(level, pos, a) && anchored(level, pos, b);
        if who.living && !across(west, east) && !across(north, south) {
            if let (false, Ok(mut torn)) = (level.is_client_side(), TORN.lock()) {
                torn.push((event.dimension.to_string(), pos));
            }
            return;
        }
        let [x, y, z] = who.velocity;
        if y > -0.4 {
            return;
        }
        let player = event.kind == "minecraft:player";
        let back = if player && level.is_client_side() && JUMPS.load(Ordering::Relaxed) {
            -1.3
        } else if player && who.shift_key_down {
            -0.1
        } else {
            -0.8
        };
        // Writes go with an effect; this one does nothing to who is not cold.
        let anchor = InsideEffect::ClearFreeze;
        let thrown = [x * 1.1, y * back, z * 1.1];
        event.run_before(anchor, EntityWrite::SetMovement(thrown));
        event.run_before(anchor, EntityWrite::ResetFallDistance);
    }
}

struct Resin;

#[mod_api::horizon_part]
impl BlockPart for Resin {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        Some(solid(level, [x, y - 1, z]))
    }

    /// The original also takes a quarter off the fall so far, which no write can: who falls into
    /// resin is slowed, and hurt as on the block below.
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if let Some(who) = level.swept_entity() {
            let [x, y, z] = who.velocity;
            let slowed = [x * 0.6, y * 0.85, z * 0.6];
            event.run_before(InsideEffect::ClearFreeze, EntityWrite::SetMovement(slowed));
        }
    }
}
