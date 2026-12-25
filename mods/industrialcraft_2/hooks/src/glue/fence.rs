//! The iron fence (`BlockPoleFence`): a lone post is a pole. One that a magnetizer raised lifts who
//! touches it in metal boots, and each such tick takes one from its state.

use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const FENCE: &str = "industrialcraft_2:iron_fence";
/// `IMetalArmor`, and the game's own iron, gold and chain boots.
const BOOTS: [&str; 7] = [
    "minecraft:iron_boots",
    "minecraft:golden_boots",
    "minecraft:chainmail_boots",
    "industrialcraft_2:bronze_boots",
    "industrialcraft_2:nanosuit_boots",
    "industrialcraft_2:quantumsuit_boots",
    "industrialcraft_2:static_boots",
];

/// Whether this client's player wears metal boots.
static SHOD: AtomicBool = AtomicBool::new(false);

/// The poles players touch in this tick, with who does.
static TOUCHED: Mutex<Vec<(String, [i32; 3], i32)>> = Mutex::new(Vec::new());

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(FENCE);
    r.block_part(block, Fence);
}

pub fn boots(host: &dyn ClientHost) {
    let worn = host.local_equipment(EquipmentSlot::Feet);
    let shod = worn.is_some_and(|worn| BOOTS.contains(&worn.item().id(host).to_string().as_str()));
    SHOD.store(shod, Ordering::Relaxed);
}

/// Takes the lift out of the poles that gave it.
pub fn tick(host: &mut dyn ServerHost) {
    let touched = TOUCHED.lock().map(|mut all| std::mem::take(&mut *all));
    for (dimension, pos, who) in touched.unwrap_or_default() {
        let Some(level) = host.level(&dimension) else {
            continue;
        };
        let mut game = Game::at(host, level);
        let boots = game.host.entity(who as u32).and_then(|entity| {
            let living = game.host.living(entity)?;
            living.equipment(&*game.host, EquipmentSlot::Feet)
        });
        let shod = boots.is_some_and(|worn| BOOTS.contains(&game.item_id(worn.item()).as_str()));
        let left = state(&game, pos);
        if shod && left > 0 {
            game.native_set_block_property(pos, "state", &(left - 1).to_string());
        }
    }
}

fn state(game: &Game, pos: [i32; 3]) -> i32 {
    let state = game.native_block_property(pos, "state");
    state.and_then(|state| state.parse().ok()).unwrap_or(0)
}

struct Fence;

#[mod_api::horizon_part]
impl BlockPart for Fence {
    fn entity_inside(&self, level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if event.kind != "minecraft:player" {
            return;
        }
        let states = level.block_states();
        let value = |key: &str| {
            event
                .state
                .property(&states, key)
                .ok()
                .flatten()
                .map(str::to_string)
        };
        let arm = |side: &&str| value(side).as_deref() == Some("true");
        if ["north", "south", "west", "east"].iter().any(arm) {
            return;
        }
        let raised = value("state").is_some_and(|state| state != "0");
        let Some(who) = level.swept_entity() else {
            return;
        };
        let BlockPos { x, y, z } = event.pos;
        if !level.is_client_side() {
            if let (true, Ok(mut touched)) = (raised, TOUCHED.lock()) {
                touched.push((event.dimension.to_string(), [x, y, z], event.entity));
            }
            return;
        }
        // Who sneaks holds on (`ah()`).
        let sneaks = who.shift_key_down;
        let [mx, mut my, mz] = who.velocity;
        let mut held = false;
        if raised && SHOD.load(Ordering::Relaxed) {
            my += 0.075;
            if my > 0.0 {
                my *= 1.03;
                held = true;
            }
            my = my.min(if sneaks { 0.3 } else { 1.5 });
        } else if sneaks {
            if my < -0.25 {
                my *= 0.9;
            } else {
                held = true;
            }
        } else {
            return;
        }
        // Writes go with an effect; this one does nothing to who is not cold.
        let anchor = InsideEffect::ClearFreeze;
        event.run_before(anchor, EntityWrite::SetMovement([mx, my, mz]));
        if held {
            event.run_before(anchor, EntityWrite::ResetFallDistance);
        }
    }
}
