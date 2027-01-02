use crate::stack;
use mod_api::*;
use rekkit_hooks::game::Game;
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};

pub const DOOR: &str = "thaumrust_4:arcane_door";
pub const PLATE: &str = "thaumrust_4:arcane_pressure_plate";
pub const GLASS: &str = "thaumrust_4:warded_glass";
pub const STONE: &str = "thaumrust_4:warded_stone";
const IRON_KEY: &str = "thaumrust_4:iron_arcane_key";
const GOLD_KEY: &str = "thaumrust_4:gold_arcane_key";
const WARD_KEY: &str = "ward";
const LOCK_KEY: &str = "lock";
const MODES: u8 = 3;
const REFUSE: &str = "The door refuses to budge.";

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Ward {
    owner: Option<u128>,
    allowed: Vec<u128>,
    mode: u8,
    powered: bool,
    covers: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Lock {
    at: [i32; 3],
}

impl Ward {
    fn allows(&self, who: u128) -> bool {
        self.owner.is_none() || self.owner == Some(who) || self.allowed.contains(&who)
    }
}

fn is_ward(id: &str) -> bool {
    matches!(id, DOOR | PLATE | GLASS | STONE)
}

fn anchor(game: &Game<'_>, pos: [i32; 3]) -> [i32; 3] {
    match game.native_block_property(pos, "half").as_deref() {
        Some("upper") => [pos[0], pos[1] - 1, pos[2]],
        _ => pos,
    }
}

fn with<R>(host: &mut dyn ServerHost, pos: [i32; 3], f: impl FnOnce(&mut Ward) -> R) -> Option<R> {
    let mut game = Game::new(host)?;
    let at = anchor(&game, pos);
    game.native_with_mod_block_entity(at, |other| {
        let mut ward: Ward = machine::get(&other.nbt, WARD_KEY).unwrap_or_default();
        let out = f(&mut ward);
        machine::put(&mut other.nbt, WARD_KEY, &ward);
        Some(out)
    })
    .flatten()
}

fn load(host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<Ward> {
    with(host, pos, |w| w.clone())
}

pub fn placed(host: &mut dyn ServerHost, pos: [i32; 3], player: u128) {
    with(host, pos, |w| w.owner = Some(player));
}

pub fn guards(host: &mut dyn ServerHost, pos: [i32; 3], player: u128) -> bool {
    let warded = Game::new(host).is_some_and(|game| is_ward(&game.native_block(pos)));
    if !warded {
        return false;
    }
    let wand = crate::wand::held(host, player).is_some();
    with(host, pos, |w| {
        w.owner.is_some() && (!w.allows(player) || !wand)
    })
    .unwrap_or(false)
}

pub fn break_speed(host: &mut dyn ServerHost, event: &mut PlayerBreakSpeedEvent) {
    let who = host
        .entity(event.player)
        .and_then(|entity| host.living(entity))
        .and_then(|living| living.player(&*host))
        .map(|player| player.uuid());
    if let Some(who) = who
        && guards(host, event.pos, who)
    {
        event.cancelled = true;
    }
}

pub fn explosion_detonate(host: &mut dyn ServerHost, event: &mut ExplosionDetonateEvent<'_>) {
    if let Some(game) = Game::new(host) {
        event
            .blocks
            .retain(|pos| !is_ward(&game.native_block(*pos)));
    }
}

pub fn cover(host: &mut dyn ServerHost, pos: [i32; 3], player: u128) -> bool {
    let Some(before) = Game::new(host).map(|game| game.native_block(pos)) else {
        return false;
    };
    if is_ward(&before) {
        return false;
    }
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    if !game.set_block(pos, STONE) {
        return false;
    }
    drop(game);
    with(host, pos, |w| {
        w.owner = Some(player);
        w.covers = Some(before);
    })
    .is_some()
}

pub fn uncover(host: &mut dyn ServerHost, pos: [i32; 3], player: u128) -> bool {
    let Some(covers) = with(host, pos, |w| {
        if w.allows(player) {
            w.covers.clone()
        } else {
            None
        }
    })
    .flatten() else {
        return false;
    };
    let Some(mut game) = Game::new(host) else {
        return false;
    };
    game.set_block(pos, &covers)
}

fn toggle(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let next = if game.native_block_property(pos, "open").as_deref() == Some("true") {
        "false"
    } else {
        "true"
    };
    let other = match game.native_block_property(pos, "half").as_deref() {
        Some("upper") => [pos[0], pos[1] - 1, pos[2]],
        _ => [pos[0], pos[1] + 1, pos[2]],
    };
    game.native_set_block_property(pos, "open", next);
    game.native_set_block_property(other, "open", next);
    game.sync(pos);
}

fn tick_plate(host: &mut dyn ServerHost, pos: [i32; 3]) {
    if !Game::new(host).is_some_and(|game| game.native_block(pos) == PLATE) {
        return;
    }
    let Some(ward) = load(host, pos) else {
        return;
    };
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let [x, y, z] = pos;
    let lo = [f64::from(x), f64::from(y + 1), f64::from(z)];
    let hi = [f64::from(x + 1), f64::from(y + 2), f64::from(z + 1)];
    let found = game
        .level
        .entities_in(&*game.host, lo, hi)
        .unwrap_or_default();
    let mut on = false;
    for entity in found {
        let Some(living) = game.host.living(entity) else {
            continue;
        };
        let player = living.player(&*game.host).map(|p| p.uuid());
        on = match (ward.mode, player) {
            (0, Some(p)) => ward.allows(p),
            (1, Some(_)) | (2, None) => true,
            _ => false,
        };
        if on {
            break;
        }
    }
    if on != ward.powered {
        game.native_set_block_property(pos, "powered", if on { "true" } else { "false" });
        game.native_update_signal_neighbors(pos);
        drop(game);
        with(host, pos, |w| w.powered = on);
    }
}

fn cancel(event: &mut RightClickBlockEvent<'_>) {
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

pub fn right_click(host: &mut dyn ServerHost, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    let who = event.click.player;
    let Some(id) = Game::new(host).map(|game| game.native_block(pos)) else {
        return;
    };
    if id != DOOR && id != PLATE {
        return;
    }
    let Some(at) = Game::new(host).map(|game| anchor(&game, pos)) else {
        return;
    };
    let Some(ward) = load(host, at) else {
        return;
    };
    let Some(mut game) = Game::new(host).map(|g| g.with_player(who, event.click.stack)) else {
        return;
    };
    let held = game.held().map(|s| s.item.clone()).unwrap_or_default();
    if held == IRON_KEY || held == GOLD_KEY {
        let Some(mut key) = game.held().and_then(|s| game.engine(s)) else {
            return;
        };
        match stack::read::<Lock>(&key, LOCK_KEY) {
            None if ward.owner == Some(who) => {
                stack::write(&mut key, LOCK_KEY, &Lock { at });
                let bound = game.stack(&key);
                game.set_held(&bound);
                cancel(event);
                game.sync(pos);
            }
            Some(lock) if lock.at == at => {
                cancel(event);
                drop(game);
                if !ward.allows(who) {
                    with(host, at, |w| w.allowed.push(who));
                }
            }
            _ => {}
        }
        return;
    }
    if id == PLATE {
        if held.is_empty() && ward.owner == Some(who) {
            cancel(event);
            drop(game);
            let mode = with(host, at, |w| {
                w.mode = (w.mode + 1) % MODES;
                w.mode
            })
            .unwrap_or(0);
            if let Some(mut game) = Game::new(host).map(|g| g.with_player(who, None)) {
                game.native_chat(&format!("Arcane pressure plate mode {mode}"));
            }
        }
        return;
    }
    cancel(event);
    if ward.allows(who) {
        drop(game);
        toggle(host, pos);
    } else {
        game.native_chat(REFUSE);
    }
}

pub struct WardPart;

#[mod_api::horizon_part]
impl BlockPart for WardPart {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(player) = event.placer.and_then(|placer| placer.uuid(host)) else {
            return;
        };
        placed(host, event.pos, player);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for WardPart {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == PLATE {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tick_plate(host, event.pos);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("warded")
        .blocks(&[
            "arcane_door",
            "arcane_pressure_plate",
            "warded_glass",
            "warded_stone",
        ])
        .build();
    if let Err(error) = r.block_entity_part(&entity, WardPart) {
        log::error!("{DOOR}: {error:?}");
    }
}
