use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Mutex;
use twilight_forust::items::{FIERY_PICK, FIERY_SWORD, MAZEBREAKER, MINOTAUR_AXE};

const MAZE_PREFIX: &str = "twilight_forust:mazestone";
const MAZE_BLOCKS: [&str; 8] = [
    "twilight_forust:mazestone",
    "twilight_forust:mazestone_brick",
    "twilight_forust:chiseled_mazestone",
    "twilight_forust:decorative_mazestone_brick",
    "twilight_forust:cracked_mazestone_brick",
    "twilight_forust:mossy_mazestone_brick",
    "twilight_forust:mazestone_mosaic",
    "twilight_forust:mazestone_border",
];
const MAZE_WEAR: i32 = 15;
const MAZE_SPEED: f32 = 16.0;
const FIRE_TICKS: i32 = 300;
const AXE_BONUS: f32 = 7.0;
const SOURCE: &str = "minecraft:player_attack";

static CHARGED: Mutex<Option<i32>> = Mutex::new(None);

type Smelted = Option<([i32; 3], Vec<(ItemKey, ItemStack)>)>;

static SMELTED: Mutex<Smelted> = Mutex::new(None);

static WEAR_FREE: Mutex<bool> = Mutex::new(false);

pub fn item_durability_cancel(event: &mut ItemDurabilityCancelEvent<'_>) {
    if let Ok(mut slot) = WEAR_FREE.lock()
        && std::mem::take(&mut *slot)
    {
        event.cancelled = true;
    }
}

pub(super) fn clear() {
    if let Ok(mut charged) = CHARGED.lock() {
        *charged = None;
    }
    if let Ok(mut slot) = WEAR_FREE.lock() {
        *slot = false;
    }
    if let Ok(mut slot) = SMELTED.lock() {
        *slot = None;
    }
}

pub fn break_speed(host: HostSide, event: &mut PlayerBreakSpeedEvent) {
    let factor = match &host {
        HostSide::Server(server) => maze_speed(&**server, event),
        HostSide::Client(client) => maze_speed(&**client, event),
    };
    if let Some(factor) = factor {
        event.new_speed *= factor;
    }
}

fn maze_speed(host: &dyn Host, event: &PlayerBreakSpeedEvent) -> Option<f32> {
    let entity = host.entity(event.player)?;
    let living = host.living(entity)?;
    let held = living.equipment(host, EquipmentSlot::MainHand)?;
    if held.item().id(host) != MAZEBREAKER {
        return None;
    }
    let block = entity.level(host)?.block(host, event.pos)?;
    block
        .id(host)
        .starts_with(MAZE_PREFIX)
        .then_some(MAZE_SPEED)
}

fn acting(host: &mut dyn ServerHost) -> Option<Game<'_>> {
    let player = host.acting_player()?;
    let living = host.living(player.entity())?;
    let held = living.equipment(&*host, EquipmentSlot::MainHand)?;
    Some(Game::new(host)?.with_player(player.uuid(), Some(&held)))
}

pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> bool {
    if event.cancelled {
        return false;
    }
    let Some(mut game) = acting(host) else {
        return false;
    };
    let Some(held) = game.held().cloned() else {
        return false;
    };
    if let Ok(mut slot) = WEAR_FREE.lock() {
        *slot = false;
    }
    if MAZE_BLOCKS.contains(&game.native_block(event.pos).as_str()) && !game.is_creative() {
        if held.item == MAZEBREAKER {
            if let Ok(mut slot) = WEAR_FREE.lock() {
                *slot = true;
            }
        } else {
            game.damage_held(MAZE_WEAR);
        }
    }
    if held.item != FIERY_PICK {
        return false;
    }
    let pos = event.pos;
    let mut pairs = Vec::new();
    for drop in game.block_drops_with(pos, &held) {
        let Some(out) = game.smelt(&drop) else {
            continue;
        };
        let (Some(key), Some(engine)) = (game.key(&drop.item), game.engine(&out)) else {
            continue;
        };
        pairs.push((key, engine));
    }
    if let Ok(mut slot) = SMELTED.lock() {
        *slot = Some((pos, pairs));
    }
    false
}

pub fn block_drops(event: &mut BlockDropsEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Ok(mut slot) = SMELTED.lock() else {
        return;
    };
    let at = [event.pos.x, event.pos.y, event.pos.z];
    if slot.as_ref().is_none_or(|(pos, _)| *pos != at) {
        return;
    }
    let Some((_, pairs)) = slot.take() else {
        return;
    };
    for drop in event.drops.iter_mut() {
        let key = drop.stack.item();
        if let Some((_, out)) = pairs.iter().find(|(k, _)| *k == key) {
            let mut stack = out.clone();
            if stack.set_count(out.count() * drop.stack.count()).is_ok() {
                drop.stack = stack;
            }
        }
    }
}

pub fn attack(host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) {
    if event.cancelled {
        return;
    }
    let Some(game) = acting(host) else {
        return;
    };
    let Some(held) = game.held() else {
        return;
    };
    let ignite = held.item == FIERY_SWORD || held.item == FIERY_PICK;
    let axe = held.item == MINOTAUR_AXE;
    if !ignite && !axe {
        return;
    }
    let Ok(id) = u32::try_from(event.entity) else {
        return;
    };
    let Some(entity) = host.entity(id) else {
        return;
    };
    if ignite {
        entity.set_remaining_fire_ticks(host, FIRE_TICKS);
        return;
    }
    let Ok(mut charged) = CHARGED.lock() else {
        return;
    };
    if *charged == Some(event.entity) {
        *charged = None;
        drop(charged);
        entity.hurt(host, SOURCE, AXE_BONUS, None, None);
        return;
    }
    let Some(player) = host.acting_player() else {
        return;
    };
    if player.entity().is_sprinting(host).unwrap_or(false) {
        *charged = Some(event.entity);
    }
}
