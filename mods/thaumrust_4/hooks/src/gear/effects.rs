use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use rekkit_hooks::{Game, Stack};
use tc::aspect::AspectList;

use crate::{gear, stack, wand};

const NS: &str = "thaumrust_4:";
const BOOTS: &str = "boots_of_the_traveler";
const HARNESS: &str = "thaumostatic_harness";
const VIS_AMULET: &str = "amulet_of_vis_storage";
const GIRDLE: &str = "hover_girdle";
const CHARGED: &str = "charged_ring_of_shielding";
const EMERGENCY: &str = "amulet_of_emergency_shielding";
const SHIELDS: [(&str, i32); 7] = [
    ("ring_of_runic_shielding", 1),
    ("charged_ring_of_shielding", 4),
    ("revitalizing_ring_of_shielding", 4),
    ("kinetic_girdle_of_shielding", 9),
    ("girdle_of_runic_shielding", 10),
    ("amulet_of_emergency_shielding", 7),
    ("amulet_of_runic_shielding", 8),
];
const FEET: usize = 36;
const CHEST: usize = 38;
const AMULET_SLOT: usize = 0;
const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];
const FEED_EVERY: i64 = 5;
const FEED_MAX: i32 = 5;
const WALK: f64 = 0.13;
const WALK_BASE: f64 = 0.1;
const STEP: f64 = 1.0;
const STEP_BASE: f64 = 0.6;
const FALL_PER_TICK: f64 = 0.25;
const SHIELD_WAIT: i64 = 80;
const CYCLE_MS: i64 = 2000;
const CYCLE_CUT_MS: i64 = 500;
const MS_PER_TICK: i64 = 50;
const SHIELD_COST: i32 = 50;
const EMERGENCY_COOLDOWN: i64 = 1200;
const EMERGENCY_PER_AMULET: i32 = 8;
const UNSHIELDED: [&str; 4] = [
    "minecraft:drown",
    "minecraft:wither",
    "minecraft:out_of_world",
    "minecraft:starve",
];
const HARNESS_CYCLE: i64 = 360;
const GIRDLE_CYCLE: i64 = 288;

#[derive(Default)]
struct Mind {
    id: u32,
    now: i64,
    charge: i32,
    max: i32,
    next: i64,
    delay: i64,
    emergency: i64,
    amulets: i32,
    burn: i64,
    boots: bool,
    hover: bool,
}

static MINDS: Mutex<BTreeMap<u128, Mind>> = Mutex::new(BTreeMap::new());

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn game(host: &mut dyn ServerHost, uuid: u128) -> Option<Game<'_>> {
    Some(Game::new(host)?.with_player(uuid, None))
}

fn count(worn: &[Stack], id: &str) -> i32 {
    i32::try_from(
        worn.iter()
            .filter(|s| s.item.strip_prefix(NS) == Some(id))
            .count(),
    )
    .unwrap_or(0)
}

fn wearing(host: &mut dyn ServerHost, uuid: u128, slot: usize, id: &str) -> bool {
    game(host, uuid)
        .and_then(|mut g| g.slot(slot))
        .is_some_and(|s| s.item.strip_prefix(NS) == Some(id))
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let id = player.entity().id();
    let worn = gear::worn(&*host, uuid);
    let boots = wearing(host, uuid, FEET, BOOTS);
    let harness = wearing(host, uuid, CHEST, HARNESS);
    let Some(time) = game(host, uuid).map(|g| g.game_time()) else {
        return;
    };
    let max: i32 = SHIELDS
        .iter()
        .map(|&(name, points)| points * count(&worn, name))
        .sum();
    let charged = i64::from(count(&worn, CHARGED));
    let cycle = ((CYCLE_MS - CYCLE_CUT_MS * charged).max(0)) / MS_PER_TICK;
    let girdle = count(&worn, GIRDLE) > 0;
    let mut cost = AspectList::new();
    cost.add("aer", SHIELD_COST);
    cost.add("terra", SHIELD_COST);

    let (boots_changed, hover_off) = {
        let mut minds = lock(&MINDS);
        let mind = minds.entry(uuid).or_default();
        mind.id = id;
        mind.now = time;
        mind.max = max;
        mind.amulets = count(&worn, EMERGENCY);
        mind.charge = mind.charge.min(max);
        if mind.delay > 0 {
            mind.delay -= 1;
        } else if mind.charge < max && time >= mind.next && wand::pay(host, uuid, &cost) {
            mind.charge += 1;
            mind.next = time + cycle;
        }
        let changed = mind.boots != boots;
        mind.boots = boots;
        let off = !harness && mind.hover;
        (changed, off)
    };

    let entity = player.entity();
    if boots_changed && let Some(living) = host.living(entity) {
        living.set_attribute_base(
            host,
            "minecraft:movement_speed",
            if boots { WALK } else { WALK_BASE },
        );
        living.set_attribute_base(
            host,
            "minecraft:step_height",
            if boots { STEP } else { STEP_BASE },
        );
    }
    if boots
        && let Some(fall) = entity.fall_distance(&*host)
        && fall > 0.0
    {
        entity.set_fall_distance(host, (fall - FALL_PER_TICK).max(0.0));
    }
    if harness || hover_off {
        flight(host, uuid, player, harness && !hover_off, girdle);
    }
    if time % FEED_EVERY == 0 {
        feed(host, uuid, &worn);
    }
}

fn flight(host: &mut dyn ServerHost, uuid: u128, player: PlayerRef, on: bool, girdle: bool) {
    let Some(mut abilities) = player.abilities(&*host) else {
        return;
    };
    let mut energy = 0;
    let mut fuel = None;
    if on
        && let Some(mut game) = game(host, uuid)
        && let Some(stat) = game.slot(CHEST)
        && let Some(item) = game.engine(&stat)
    {
        energy = stack::read::<i32>(&item, "energy").unwrap_or(0);
        fuel = Some((game, item));
    }
    let mut lift = false;
    {
        let mut minds = lock(&MINDS);
        let mind = minds.entry(uuid).or_default();
        if on && abilities.flying && energy > 0 {
            mind.burn += 1;
            if mind.burn >= if girdle { GIRDLE_CYCLE } else { HARNESS_CYCLE } {
                mind.burn = 0;
                energy -= 1;
                lift = true;
            }
        }
        mind.hover = on && energy > 0;
    }
    if let Some((mut game, mut item)) = fuel
        && lift
    {
        stack::write(&mut item, "energy", &energy);
        let new = game.stack(&item);
        game.set_slot(CHEST, Some(&new));
    }
    let may = on && energy > 0;
    if abilities.may_fly != may || (!may && abilities.flying) {
        abilities.may_fly = may;
        if !may {
            abilities.flying = false;
        }
        player.set_abilities(host, abilities);
    }
}

fn feed(host: &mut dyn ServerHost, uuid: u128, worn: &[Stack]) {
    let Some(carried) = worn
        .iter()
        .find(|s| s.item.strip_prefix(NS) == Some(VIS_AMULET))
    else {
        return;
    };
    let Some(mut wand) = wand::held(host, uuid) else {
        return;
    };
    let Some(mut amulet) = game(host, uuid).and_then(|g| g.engine(carried)) else {
        return;
    };
    let mut vis: [i32; 6] = stack::read(&amulet, "vis").unwrap_or([0; 6]);
    let mut moved = false;
    for (i, tag) in PRIMALS.iter().enumerate() {
        let take = vis[i].min(FEED_MAX);
        if take <= 0 {
            continue;
        }
        let put = wand.add_vis(tag, take);
        if put > 0 {
            vis[i] -= put;
            moved = true;
        }
    }
    if !moved {
        return;
    }
    stack::write(&mut amulet, "vis", &vis);
    let Some(new) = game(host, uuid).map(|g| g.stack(&amulet)) else {
        return;
    };
    gear::set(host, uuid, AMULET_SLOT, Some(new));
    wand::store(host, uuid, &wand);
}

pub fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    if event.kind != "minecraft:player" || UNSHIELDED.contains(&event.source.damage_type) {
        return;
    }
    let Ok(id) = u32::try_from(event.entity) else {
        return;
    };
    let mut minds = lock(&MINDS);
    let Some(mind) = minds.values_mut().find(|mind| mind.id == id) else {
        return;
    };
    let mut damage = event.container.new_damage();
    if mind.charge > 0 {
        let charge = mind.charge as f32;
        if charge > damage {
            mind.charge -= damage as i32;
            damage = 0.0;
        } else {
            damage -= charge;
            mind.charge = 0;
        }
        event.container.set_new_damage(damage);
    }
    if mind.charge == 0 && mind.amulets > 0 && mind.now >= mind.emergency {
        mind.charge = mind.max.min(EMERGENCY_PER_AMULET * mind.amulets);
        mind.emergency = mind.now + EMERGENCY_COOLDOWN;
    }
    if mind.charge == 0 {
        mind.delay = SHIELD_WAIT;
    }
}
