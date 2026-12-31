use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use tc::aspect::AspectList;
use tc::runic;

use rekkit_hooks::{Game, Stack};

use crate::{gear, stack};

const NS: &str = "thaumrust_4:";
const EMERGENCY_AMULET: &str = "amulet_of_emergency_shielding";
const CHARGED_RING: &str = "charged_ring_of_shielding";
const KINETIC_GIRDLE: &str = "kinetic_girdle_of_shielding";
const REVITALIZING_RING: &str = "revitalizing_ring_of_shielding";
const REGENERATION: &str = "minecraft:regeneration";
const VIS_AMULET: &str = "amulet_of_vis_storage";
const AMULET_SLOT: usize = 0;
const PRIMALS: [&str; 6] = ["aer", "terra", "ignis", "aqua", "ordo", "perditio"];
const KINETIC: usize = 0;
const HEAL: usize = 1;
const AMULET: usize = 2;

#[derive(PayloadCodec)]
pub struct Charge {
    pub charge: i32,
    pub max: i32,
}

#[derive(Default)]
struct Shield {
    charge: i32,
    max: i32,
    charged: i32,
    kinetic: i32,
    healing: i32,
    emergency: i32,
    wait: u32,
    countdown: u32,
    cool: [u32; 3],
    burst: Option<i32>,
    heal: Option<i32>,
    sent: Option<(i32, i32)>,
}

static SHIELDS: Mutex<BTreeMap<i32, Shield>> = Mutex::new(BTreeMap::new());
static MINE: Mutex<Option<(i32, i32)>> = Mutex::new(None);
static TO_CLIENT: OnceLock<ToClient<Charge>> = OnceLock::new();

fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn kind(item: &str) -> &str {
    item.strip_prefix(NS).unwrap_or(item)
}

pub fn bind(to_client: ToClient<Charge>) {
    let _ = TO_CLIENT.set(to_client);
}

pub fn receive(charge: i32, max: i32) {
    *lock(&MINE) = Some((charge, max));
}

pub fn shown() -> Option<(i32, i32)> {
    *lock(&MINE)
}

fn push(host: &mut dyn ServerHost, player: PlayerRef, charge: i32, max: i32) {
    if let Some(to_client) = TO_CLIENT.get() {
        let _ = to_client.send(host, player, &Charge { charge, max });
    }
}

fn vis_cost() -> AspectList {
    let mut cost = AspectList::new();
    cost.add("aer", runic::POINT_COST);
    cost.add("terra", runic::POINT_COST);
    cost
}

fn pay_amulet(host: &mut dyn ServerHost, uuid: u128, cost: &AspectList) -> bool {
    let worn = gear::worn(&*host, uuid);
    let Some(carried) = worn
        .iter()
        .find(|s| s.item.strip_prefix(NS) == Some(VIS_AMULET))
    else {
        return false;
    };
    let Some(mut amulet) = Game::new(host).and_then(|g| g.engine(carried)) else {
        return false;
    };
    let mut vis: [i32; 6] = stack::read(&amulet, "vis").unwrap_or([0; 6]);
    for (tag, n) in cost.iter() {
        let Some(i) = PRIMALS.iter().position(|p| *p == tag) else {
            return false;
        };
        if vis[i] < n {
            return false;
        }
        vis[i] -= n;
    }
    stack::write(&mut amulet, "vis", &vis);
    let Some(new) = Game::new(host).map(|g| g.stack(&amulet)) else {
        return false;
    };
    gear::set(host, uuid, AMULET_SLOT, Some(new))
}

fn harden(host: &mut dyn ServerHost, items: &[Stack]) -> i32 {
    let Some(game) = Game::new(host) else {
        return 0;
    };
    items
        .iter()
        .filter(|s| runic::base(kind(&s.item)) > 0)
        .filter_map(|s| game.engine(s))
        .map(|s| stack::read::<i32>(&s, "harden").unwrap_or(0))
        .sum()
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = event.stack.item().id(host).to_string();
    if runic::base(kind(&id)) > 0 {
        event.lines.push((
            Text::translate("hud.thaumrust_4.runic.recharge".to_owned(), Vec::new()),
            0xFFAA_AAAA,
        ));
    }
}

pub fn tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let id = player.entity().id() as i32;
    let items = gear::worn(&*host, uuid);
    let kinds: Vec<&str> = items.iter().map(|s| kind(&s.item)).collect();
    let count = |name: &str| kinds.iter().filter(|k| **k == name).count() as i32;
    let max: i32 = kinds.iter().map(|k| runic::base(k)).sum::<i32>() + harden(host, &items);
    if max <= 0 {
        if lock(&SHIELDS).remove(&id).is_some() {
            push(host, player, 0, 0);
        }
        return;
    }
    let (charged, kinetic, healing, emergency) = (
        count(CHARGED_RING),
        count(KINETIC_GIRDLE),
        count(REVITALIZING_RING),
        count(EMERGENCY_AMULET),
    );
    let (burst, heal, want) = {
        let mut shields = lock(&SHIELDS);
        let shield = shields.entry(id).or_insert_with(|| Shield {
            charge: max,
            ..Shield::default()
        });
        shield.max = max;
        shield.charged = charged;
        shield.kinetic = kinetic;
        shield.healing = healing;
        shield.emergency = emergency;
        shield.charge = shield.charge.min(max);
        for cool in &mut shield.cool {
            *cool = cool.saturating_sub(1);
        }
        shield.wait = shield.wait.saturating_sub(1);
        shield.countdown = shield.countdown.saturating_sub(1);
        let want = shield.charge < max && shield.wait == 0 && shield.countdown == 0;
        (shield.burst.take(), shield.heal.take(), want)
    };
    if want && (crate::wand::pay(host, uuid, &vis_cost()) || pay_amulet(host, uuid, &vis_cost())) {
        let mut shields = lock(&SHIELDS);
        if let Some(shield) = shields.get_mut(&id) {
            shield.charge = (shield.charge + 1).min(max);
            shield.countdown = runic::interval(charged);
        }
    }
    let entity = player.entity();
    if let Some(amplifier) = heal
        && let Some(effect) = host.effect_key(REGENERATION)
        && let Some(living) = host.living(entity)
    {
        let _ = living.add_effect(
            host,
            &ActiveEffect::new(effect, runic::HEAL_TICKS, amplifier, false, true, true),
        );
    }
    if let Some(kinetic) = burst
        && let Some(level) = entity.level(host)
        && let Some(mut at) = entity.position(host)
    {
        at[1] += 0.9;
        let _ = level.explode(
            host,
            Some(entity),
            at,
            runic::blast(kinetic),
            false,
            ExplosionInteraction::None,
            ExplosionSettings::default(),
        );
    }
    let (charge, send) = {
        let mut shields = lock(&SHIELDS);
        let Some(shield) = shields.get_mut(&id) else {
            return;
        };
        let now = (shield.charge, max);
        if shield.sent == Some(now) {
            return;
        }
        shield.sent = Some(now);
        (shield.charge, max)
    };
    push(host, player, charge, send);
}

pub fn hurt(event: &mut LivingIncomingDamageEvent<'_>) {
    if event.kind != "minecraft:player" {
        return;
    }
    let mut shields = lock(&SHIELDS);
    let Some(shield) = shields.get_mut(&event.entity) else {
        return;
    };
    let (rest, charge) = runic::absorb(shield.charge, event.container.new_damage());
    shield.charge = charge;
    if charge == 0 {
        if shield.kinetic > 0 && shield.cool[KINETIC] == 0 {
            shield.burst = Some(shield.kinetic);
            shield.cool[KINETIC] = runic::KINETIC_COOLDOWN;
        }
        if shield.healing > 0 && shield.cool[HEAL] == 0 {
            shield.heal = Some(shield.healing);
            shield.cool[HEAL] = runic::HEAL_COOLDOWN;
        }
        if shield.emergency > 0 && shield.cool[AMULET] == 0 {
            shield.charge = (runic::EMERGENCY * shield.emergency).min(shield.max);
            shield.cool[AMULET] = runic::COOLDOWN;
        }
        if shield.charge == 0 {
            shield.wait = runic::WAIT;
        }
    }
    event.container.set_new_damage(rest);
}
