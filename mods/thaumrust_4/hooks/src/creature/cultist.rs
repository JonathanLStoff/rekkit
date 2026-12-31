use super::guardian;
use super::saved;
use super::{CULTIST_CLERIC, CULTIST_KNIGHT};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::game::Stack as Engine;

const CULTIST_BOOTS: &str = "thaumrust_4:crimson_boots";
const KNIGHT_GEAR: [(EquipmentSlot, &str); 4] = [
    (EquipmentSlot::Head, "thaumrust_4:crimson_plate_helmet"),
    (EquipmentSlot::Chest, "thaumrust_4:crimson_plate_chestplate"),
    (EquipmentSlot::Legs, "thaumrust_4:crimson_plate_leggings"),
    (EquipmentSlot::Feet, CULTIST_BOOTS),
];
const ROBE_HOOD: &str = "thaumrust_4:crimson_robe_hood";
const CLERIC_GEAR: [(EquipmentSlot, &str); 3] = [
    (EquipmentSlot::Head, ROBE_HOOD),
    (EquipmentSlot::Chest, "thaumrust_4:crimson_robe_robe"),
    (EquipmentSlot::Legs, "thaumrust_4:crimson_robe_leggings"),
];
const RARE_ONE_IN: u32 = 100;
const VOID_ONE_IN: u32 = 5;
const WEAPON: &str = "minecraft:iron_sword";
const VOID_SWORD: &str = "thaumrust_4:void_metal_sword";
const THAUMIUM_SWORD: &str = "thaumrust_4:thaumium_sword";
const BOOTS_ONE_IN: u32 = 10;
const FIREBALL_PERCENT: u32 = 66;
const FIREBALLS: u32 = 3;
const FIREBALL_SPEED: f64 = 1.0;
const ORB_SPEED: f64 = 0.66;

pub(super) fn wear(host: &mut dyn ServerHost, living: LivingRef, slot: EquipmentSlot, key: &str) {
    let Some(game) = Game::new(host) else {
        return;
    };
    let Some(stack) = game.engine(&Engine {
        item: key.into(),
        count: 1,
        damage: 0,
        extra: None,
    }) else {
        return;
    };
    let _ = living.set_equipment(game.host, slot, Some(stack));
}

pub fn dress(host: &mut dyn ServerHost, id: u32, kind: &str) {
    let mut saved = saved::read(host, id);
    if saved.dressed {
        return;
    }
    saved.dressed = true;
    saved::write(host, id, saved);
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    if kind == CULTIST_KNIGHT {
        for (slot, key) in KNIGHT_GEAR {
            wear(host, living, slot, key);
        }
        if saved::roll(host, id, RARE_ONE_IN) != Some(0) {
            wear(host, living, EquipmentSlot::MainHand, WEAPON);
        } else if saved::roll(host, id, VOID_ONE_IN) == Some(0) {
            wear(host, living, EquipmentSlot::Head, ROBE_HOOD);
            wear(host, living, EquipmentSlot::MainHand, VOID_SWORD);
        } else {
            wear(host, living, EquipmentSlot::MainHand, THAUMIUM_SWORD);
            if saved::roll(host, id, 2) == Some(0) {
                let _ = living.set_equipment(host, EquipmentSlot::Head, None);
            }
        }
    } else if kind == CULTIST_CLERIC {
        for (slot, key) in CLERIC_GEAR {
            wear(host, living, slot, key);
        }
        if saved::roll(host, id, BOOTS_ONE_IN) == Some(0) {
            wear(host, living, EquipmentSlot::Feet, CULTIST_BOOTS);
        }
    }
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(at) = guardian::aim(host, id) else {
        return;
    };
    if saved::roll(host, id, 100).is_some_and(|n| n < FIREBALL_PERCENT) {
        for _ in 0..FIREBALLS {
            let _ = guardian::shoot(host, id, at, FIREBALL_SPEED);
        }
    } else {
        let _ = guardian::shoot(host, id, at, ORB_SPEED);
    }
}
