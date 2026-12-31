use mod_api::*;
use rekkit_hooks::{Game, Stack, machine};
use serde::{Deserialize, Serialize};
use twilight_forust::items::{TOWER_KEY, keep_tier, kept_slot, life_tier};

use super::ID;

#[derive(Clone, Default, Serialize, Deserialize)]
struct Kept {
    slot: u32,
    item: String,
    count: u32,
    damage: u32,
    extra: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct Stash {
    #[serde(default)]
    armed: bool,
    stacks: Vec<Kept>,
}

static STASH: AttachmentType<Stash> = AttachmentType {
    namespace: ID,
    name: "kept_inventory",
    default: Stash::default,
    codec: Some(AttachmentCodec {
        encode: |stash| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, stash);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: true,
    sync: false,
};

fn held(host: &mut dyn ServerHost, uuid: u128) -> Vec<(u32, ItemStack)> {
    let Ok(snapshot) = host.server_player_inventory(uuid, PlayerInventoryKind::Player) else {
        return Vec::new();
    };
    snapshot
        .slots
        .into_iter()
        .enumerate()
        .filter_map(|(slot, stack)| Some((slot as u32, stack?)))
        .collect()
}

fn keep_inventory(host: &mut dyn ServerHost) -> bool {
    matches!(
        host.game_rule("keep_inventory"),
        Ok(GameRuleValue::Bool(true))
    )
}

fn kept(slot: u32, stack: &Stack, count: u32) -> Kept {
    Kept {
        slot,
        item: stack.item.clone(),
        count,
        damage: stack.damage,
        extra: stack.extra.clone(),
    }
}

fn best_life(host: &mut dyn ServerHost, uuid: u128) -> Option<(u8, u32, ItemStack)> {
    let items = held(host, uuid);
    let game = Game::new(host)?;
    items
        .into_iter()
        .filter_map(|(slot, stack)| Some((life_tier(&game.stack(&stack).item)?, slot, stack)))
        .max_by_key(|(tier, _, _)| *tier)
}

fn uuid_of(host: &mut dyn ServerHost, entity: u32) -> Option<u128> {
    host.players()
        .server_players()
        .into_iter()
        .find(|player| player.entity().id() == entity)
        .map(|player| player.uuid())
}

pub fn saves(host: &mut dyn ServerHost, entity: u32) -> bool {
    let Some(player) = host
        .players()
        .server_players()
        .into_iter()
        .find(|player| player.entity().id() == entity)
    else {
        return false;
    };
    let uuid = player.uuid();
    let Some((tier, slot, stack)) = best_life(host, uuid) else {
        return false;
    };
    take_one(host, uuid, slot, &stack);
    heal(host, player, tier);
    true
}

fn heal(host: &mut dyn ServerHost, player: PlayerRef, tier: u8) {
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    if tier >= 2 {
        let full = living.max_health(&*host).unwrap_or(20.0);
        living.set_health(host, full);
        for (key, ticks, level) in [
            ("minecraft:regeneration", 600, 3),
            ("minecraft:resistance", 600, 0),
            ("minecraft:fire_resistance", 600, 0),
        ] {
            add_effect(host, living, key, ticks, level);
        }
    } else {
        living.set_health(host, 8.0);
        add_effect(host, living, "minecraft:regeneration", 100, 0);
    }
}

fn add_effect(host: &mut dyn ServerHost, living: LivingRef, key: &str, ticks: i32, level: i32) {
    if let Some(effect) = host.effect_key(key) {
        living.add_effect(
            host,
            &ActiveEffect::new(effect, ticks, level, false, true, true),
        );
    }
}

fn take_one(host: &mut dyn ServerHost, uuid: u128, slot: u32, stack: &ItemStack) {
    let Some(game) = Game::new(host) else {
        return;
    };
    let s = game.stack(stack);
    let spare = (s.count > 1).then(|| Stack {
        item: s.item.clone(),
        count: s.count - 1,
        damage: s.damage,
        extra: s.extra.clone(),
    });
    let rest = spare.and_then(|spare| game.engine(&spare));
    if let Some(player) = host.player(uuid) {
        player.set_inventory_slot(host, slot, rest).ok();
    }
}

fn place(host: &mut dyn ServerHost, uuid: u128, slot: u32, stack: &Stack) -> bool {
    let Some(item) = Game::new(host).and_then(|game| game.engine(stack)) else {
        return false;
    };
    let free = !held(host, uuid).iter().any(|(at, _)| *at == slot);
    if let Some(player) = host.player(uuid)
        && free
        && player
            .set_inventory_slot(host, slot, Some(item.clone()))
            .is_ok()
    {
        return true;
    }
    if host
        .server_give_inventory_stack(uuid, PlayerInventoryKind::Player, &item)
        .is_ok()
    {
        return true;
    }
    let Some(at) = host
        .player(uuid)
        .and_then(|player| player.entity().position(&*host))
    else {
        return false;
    };
    let pos = at.map(|v| v.floor() as i32);
    Game::new(host).is_some_and(|mut game| {
        game.pop_resource(pos, stack.clone());
        true
    })
}

fn store_kept(host: &mut dyn ServerHost, uuid: u128) {
    if keep_inventory(host) {
        return;
    }
    let holder = Holder::Player(uuid);
    let old = STASH
        .get_existing(host, holder)
        .ok()
        .flatten()
        .unwrap_or_default();
    if old.armed {
        return;
    }
    let Some(player) = host.player(uuid) else {
        return;
    };
    let selected = player.selected_slot(&*host).unwrap_or(0) as u32;
    let items = held(host, uuid);
    let Some(game) = Game::new(host) else {
        return;
    };
    let stacks: Vec<Stack> = items.iter().map(|(_, stack)| game.stack(stack)).collect();
    let tier = stacks.iter().filter_map(|s| keep_tier(&s.item)).max();
    let charm = tier.and_then(|tier| {
        items
            .iter()
            .zip(&stacks)
            .find(|(_, s)| keep_tier(&s.item) == Some(tier))
            .map(|((slot, _), _)| *slot)
    });

    let mut fresh: Vec<Kept> = Vec::new();
    let mut takes: Vec<(u32, ItemStack)> = Vec::new();
    let mut trims: Vec<(u32, ItemStack)> = Vec::new();
    for ((slot, snapshot), s) in items.iter().zip(&stacks) {
        let kept_here = tier.is_some_and(|tier| kept_slot(tier, *slot, selected));
        if Some(*slot) == charm {
            if kept_here {
                fresh.extend((s.count > 1).then(|| kept(*slot, s, s.count - 1)));
                takes.push((*slot, snapshot.clone()));
            } else {
                trims.push((*slot, snapshot.clone()));
            }
        } else if s.item == TOWER_KEY || kept_here {
            fresh.push(kept(*slot, s, s.count));
            takes.push((*slot, snapshot.clone()));
        }
    }
    if fresh.is_empty() && takes.is_empty() && trims.is_empty() {
        return;
    }

    let mut armed = old.clone();
    armed.armed = true;
    armed.stacks.extend(fresh.iter().cloned());
    if let Err(error) = STASH.set(host, holder, armed) {
        log::error!("kept inventory could not be saved, nothing taken: {error:?}");
        return;
    }

    let mut failed: Vec<u32> = Vec::new();
    for (slot, snapshot) in takes {
        if host
            .server_take_inventory_stack(uuid, PlayerInventoryKind::Player, slot, &snapshot)
            .is_err()
        {
            failed.push(slot);
        }
    }
    for (slot, snapshot) in trims {
        take_one(host, uuid, slot, &snapshot);
    }

    if !failed.is_empty() {
        let mut settled = old;
        settled
            .stacks
            .extend(fresh.into_iter().filter(|k| !failed.contains(&k.slot)));
        settled.armed = !settled.stacks.is_empty();
        if let Err(error) = STASH.set(host, holder, settled) {
            log::error!("kept inventory could not be settled: {error:?}");
        }
    }
}

fn give_back(host: &mut dyn ServerHost, uuid: u128) {
    let holder = Holder::Player(uuid);
    let Ok(Some(stash)) = STASH.get_existing(host, holder) else {
        return;
    };
    if !stash.armed && stash.stacks.is_empty() {
        return;
    }
    let mut left = Stash::default();
    for kept in stash.stacks {
        let stack = Stack {
            item: kept.item.clone(),
            count: kept.count,
            damage: kept.damage,
            extra: kept.extra.clone(),
        };
        if !place(host, uuid, kept.slot, &stack) {
            left.stacks.push(kept);
        }
    }
    left.armed = !left.stacks.is_empty();
    if let Err(error) = STASH.set(host, holder, left) {
        log::error!("kept inventory could not be settled: {error:?}");
    }
}

pub fn keep(host: &mut dyn ServerHost, entity: u32) {
    if let Some(uuid) = uuid_of(host, entity) {
        store_kept(host, uuid);
    }
}

pub fn died(host: &mut dyn ServerHost, uuid: u128) {
    store_kept(host, uuid);
}

pub fn respawned(host: &mut dyn ServerHost, uuid: u128) {
    give_back(host, uuid);
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let alive = host
        .living(player.entity())
        .and_then(|living| living.health(host))
        .is_some_and(|health| health > 0.0);
    if alive {
        give_back(host, player.uuid());
    }
}
