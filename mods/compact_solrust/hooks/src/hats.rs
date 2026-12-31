use std::collections::BTreeMap;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::{Mutex, MutexGuard, PoisonError};

use compact_solrust::hat::{Dose, offer};
use compact_solrust::makes_packet;
use mod_api::*;
use rekkit_core::eu::electric_item;
use rekkit_hooks::{Game, eu_machine};

use crate::sky;

const ORDER: [EquipmentSlot; 3] = [
    EquipmentSlot::Feet,
    EquipmentSlot::Legs,
    EquipmentSlot::Chest,
];
const NAUSEA: &str = "minecraft:nausea";

static DOSES: Mutex<BTreeMap<u128, Dose>> = Mutex::new(BTreeMap::new());

pub fn register(_: &mut dyn Registrar) {}

pub fn tick(host: &mut dyn ServerHost) {
    let scale = sky::scale_factor();
    let players: Vec<u128> = host
        .players()
        .server_players()
        .into_iter()
        .map(|player| player.uuid())
        .collect();
    locked().retain(|player, _| players.contains(player));
    for player in players {
        wear(host, player, scale);
    }
}

fn locked() -> MutexGuard<'static, BTreeMap<u128, Dose>> {
    DOSES.lock().unwrap_or_else(PoisonError::into_inner)
}

fn roll() -> f64 {
    RandomState::new().build_hasher().finish() as f64 / u64::MAX as f64
}

fn wear(host: &mut dyn ServerHost, player: u128, scale: u32) {
    let Some(game) = Game::new(host).map(|game| game.with_player(player, None)) else {
        return;
    };
    let Some(me) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(me) else {
        return;
    };
    let Some(head) = living.equipment(&*game.host, EquipmentSlot::Head) else {
        return;
    };
    let Some(voltage) = compact_solrust::hat(&game.item_id(head.item())) else {
        return;
    };
    let Some(feet) = game.feet() else {
        return;
    };
    let above = [
        feet[0].floor() as i32,
        feet[1].floor() as i32 + 1,
        feet[2].floor() as i32,
    ];
    if !(sky::sun_counts_at(&*game.host, game.level, above) && makes_packet(scale, roll())) {
        return;
    }
    let now = game.game_time();
    let mut left = voltage.packet();
    for slot in ORDER {
        let Some(mut piece) = living.equipment(&*game.host, slot) else {
            continue;
        };
        let Some(spec) = electric_item::spec(&game.item_id(piece.item())) else {
            continue;
        };
        let charge = eu_machine::charge_of(&piece);
        let room = (spec.max_charge - charge).max(0) as u32;
        let given = offer(
            left,
            voltage,
            spec.tier as u8,
            spec.transfer_limit as u32,
            room,
        );
        if given == 0 {
            continue;
        }
        eu_machine::set_charge(&mut piece, charge + given as i32);
        if living.set_equipment(game.host, slot, Some(piece)).is_ok() {
            left -= given;
        }
    }
    let nausea = {
        let mut doses = locked();
        doses
            .entry(player)
            .or_default()
            .sunny_tick(voltage, left == 0, now)
    };
    let Some(ticks) = nausea else {
        return;
    };
    let Some(key) = game.host.effect_key(NAUSEA) else {
        return;
    };
    let effect = ActiveEffect::new(key, ticks as i32, 0, false, true, true);
    living.add_effect(game.host, &effect);
}
