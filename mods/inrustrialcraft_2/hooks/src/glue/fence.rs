//! The iron fence (`BlockPoleFence`): a lone post is a pole. One that a magnetizer raised lifts who
//! touches it in metal boots, and each such tick takes one from its state.

use mod_api::*;
use rekkit_hooks::Game;
use std::sync::atomic::{AtomicBool, Ordering};

const FENCE: &str = "inrustrialcraft_2:iron_fence";
/// `IMetalArmor`, and the game's own iron, gold and chain boots.
const BOOTS: [&str; 7] = [
    "minecraft:iron_boots",
    "minecraft:golden_boots",
    "minecraft:chainmail_boots",
    "inrustrialcraft_2:bronze_boots",
    "inrustrialcraft_2:nanosuit_boots",
    "inrustrialcraft_2:quantumsuit_boots",
    "inrustrialcraft_2:static_boots",
];

/// Whether this client's player wears metal boots.
static SHOD: AtomicBool = AtomicBool::new(false);

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(FENCE);
    r.block_part(block, Fence);
}

pub fn boots(host: &dyn ClientHost) {
    let worn = host.local_equipment(EquipmentSlot::Feet);
    let shod = worn.is_some_and(|worn| BOOTS.contains(&worn.item().id(host).to_string().as_str()));
    SHOD.store(shod, Ordering::Relaxed);
}

/// Takes one from the state of each raised pole `player` touches in metal boots.
pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let entity = player.entity();
    let boots = game.host.living(entity);
    let boots = boots.and_then(|living| living.equipment(&*game.host, EquipmentSlot::Feet));
    if !boots.is_some_and(|worn| BOOTS.contains(&game.item_id(worn.item()).as_str())) {
        return;
    }
    let Some(at) = entity.position(&*game.host) else {
        return;
    };
    // The player's box, a hair smaller, as the original's collision walk takes it.
    let [low, high] = [
        [at[0] - 0.299, at[1] + 0.001, at[2] - 0.299],
        [at[0] + 0.299, at[1] + 1.799, at[2] + 0.299],
    ]
    .map(|corner| corner.map(|c: f64| c.floor() as i32));
    for x in low[0]..=high[0] {
        for y in low[1]..=high[1] {
            for z in low[2]..=high[2] {
                let pos = [x, y, z];
                let arm = |side| game.native_block_property(pos, side).as_deref() == Some("true");
                if game.native_block(pos) != FENCE
                    || ["north", "south", "west", "east"].into_iter().any(arm)
                {
                    continue;
                }
                let left = state(&game, pos);
                if left > 0 {
                    game.native_set_block_property(pos, "state", &(left - 1).to_string());
                }
            }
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
        if !level.is_client_side() {
            return;
        }
        let Some(who) = level.swept_entity() else {
            return;
        };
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
