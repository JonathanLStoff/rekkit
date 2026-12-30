//! Glue for the worn items, and for what all gear shares: the Repair enchantment mends it with vis.
//!
//! The Boots of the Traveller (`EventHandler#livingTick`, `#playerJumps`) are transient attribute modifiers that
//! the server puts on while they are worn and takes off otherwise; clients get them with the game's own sync.
//! Haste is its enchantment file's. Here is what that cannot say: it does nothing while its player flies, and adds
//! less on these boots.

use crate::glue::aura;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::arcane_bore::level_of;
use tc::items::vis_repair::{MEND_VIS, REPAIRABLE, mended, mends_in};

const NAMESPACE: &str = "thaumrust_3:";

const BOOTS: &str = "thaumrust_3:boots_of_the_traveller";
const PLAYER: &str = "minecraft:player";
/// Our own attribute: a player's acceleration in the air, as a multiple of the game's.
const AIR_SPEED: &str = "thaumrust_3:air_speed";
/// What the boots add to a player's attributes.
const BOOT_POWERS: [(&str, f64); 5] = [
    // 0.155 instead of 0.1.
    ("minecraft:movement_speed", 0.055),
    // 0.033 instead of 0.02.
    (AIR_SPEED, 0.65),
    // One block instead of 0.6.
    ("minecraft:step_height", 0.4),
    ("minecraft:jump_strength", 0.275),
    // The original multiplied the motion in water by 1.133 a tick: 0.214 blocks a tick instead of 0.1. This
    // gives the same on the ground, and cannot run away with the weaker drag of sprint swimming.
    ("minecraft:water_movement_efficiency", 0.28),
];
const HASTE: &str = "thaumrust_3:haste";
/// What a level of Haste adds too much on the boots: its file gives any boots 0.015 and 0.495, the original gave
/// these 0.007 and 0.231 (0.007 * 0.66 of the game's 0.02).
const HASTE_EXCESS: [(&str, f64); 2] = [("minecraft:movement_speed", 0.008), (AIR_SPEED, 0.264)];
/// The blocks of a fall that the boots forget each tick.
const FALL_RELIEF: f64 = 0.25;

/// The entity ids of the players who fly, as of each side's last tick: the speed event does not say.
struct Flyers {
    server: Vec<u32>,
    /// The client only moves its own player.
    client: Option<u32>,
}

static FLYERS: Mutex<Flyers> = Mutex::new(Flyers::new());

fn flyers() -> MutexGuard<'static, Flyers> {
    FLYERS.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Flyers {
    const fn new() -> Self {
        Self {
            server: Vec::new(),
            client: None,
        }
    }

    fn note(&mut self, player: u32, flying: bool) {
        self.server.retain(|other| *other != player);
        if flying {
            self.server.push(player);
        }
    }

    fn flies(&self, side: LoopSide, player: u32) -> bool {
        match side {
            LoopSide::Client => self.client == Some(player),
            _ => self.server.contains(&player),
        }
    }
}

/// `client_tick_post`.
pub fn client_tick(host: &dyn ClientHost) {
    let player = host.local_player();
    let flying = player.filter(|player| player.abilities(host).is_some_and(|a| a.flying));
    flyers().client = flying.map(|player| player.entity().id());
}

/// `server_stopped`.
pub fn stopped() {
    flyers().server.clear();
}

pub fn register(r: &mut dyn Registrar) {
    r.item_part_tag(REPAIRABLE, VisRepair);
    let tooltip = AttributeTooltip::default();
    if let Err(error) = r.declare_attribute(
        "air_speed",
        1.0,
        0.0,
        1024.0,
        true,
        Sentiment::Positive,
        tooltip,
    ) {
        log::error!("the air speed attribute was refused: {error:?}");
        return;
    }
    if let Err(error) = r.modify_entity_attributes(PLAYER, vec![(AIR_SPEED.into(), None)]) {
        log::error!("players got no air speed attribute: {error:?}");
    }
}

/// The boots' powers follow what the player wears; none while flying.
pub fn player_tick(host: &mut dyn ServerHost, player: PlayerRef) {
    let entity = player.entity();
    let flying = player.abilities(&*host).is_some_and(|a| a.flying);
    flyers().note(entity.id(), flying);
    let Some(living) = host.living(entity) else {
        return;
    };
    let feet = living.equipment(&*host, EquipmentSlot::Feet);
    let worn = feet.as_ref().map(|stack| stack.item().id(&*host));
    let Ok(id) = Identifier::parse(BOOTS) else {
        return;
    };
    if !boots_work(worn.as_deref(), flying) {
        for (attribute, _) in BOOT_POWERS {
            living.remove_attribute_modifier(host, attribute, &id);
        }
        return;
    }
    let haste = feet.map_or(0, |stack| level_of(&stack.enchantments(), HASTE));
    for (attribute, amount) in BOOT_POWERS {
        let amount = beside_haste(attribute, amount, haste);
        let on = living.attribute_modifiers(&*host, attribute);
        let mut on = on.iter().flatten();
        // Each change is sent to the clients.
        if on.any(|modifier| modifier.id == id && modifier.amount == amount) {
            continue;
        }
        let modifier = AttributeModifier::new(id.clone(), amount, AttributeOperation::AddValue);
        living.replace_attribute_modifier(host, attribute, modifier, ModifierLifetime::Transient);
    }
    if let Some(left) = entity.fall_distance(&*host).and_then(shorter_fall) {
        entity.set_fall_distance(host, left);
    }
}

/// `LivingEntity#getFlyingSpeed`, on both sides: what the synced attribute says, but not for creative flight.
pub fn air_speed(side: LoopSide, event: &mut LivingFlyingSpeedEvent<'_>) {
    if event.kind != PLAYER || flyers().flies(side, event.entity) {
        return;
    }
    if let Some(factor) = event.living.attribute_value(AIR_SPEED) {
        event.speed = quicker(event.speed, factor);
    }
}

fn boots_work(worn: Option<&str>, flying: bool) -> bool {
    worn == Some(BOOTS) && !flying
}

/// What the boots add when they have Haste of this level too.
fn beside_haste(attribute: &str, amount: f64, haste: u32) -> f64 {
    let mut excess = HASTE_EXCESS.iter();
    let excess = excess.find(|(name, _)| *name == attribute);
    amount - excess.map_or(0.0, |(_, a_level)| a_level * f64::from(haste))
}

/// The fall distance after a tick in the boots, if it changes.
fn shorter_fall(distance: f64) -> Option<f64> {
    (distance > FALL_RELIEF).then_some(distance - FALL_RELIEF)
}

fn quicker(speed: f32, factor: f64) -> f32 {
    (f64::from(speed) * factor) as f32
}

/// Mends gear in the hotbar and in the armour slots of a player.
struct VisRepair;

#[mod_api::horizon_part]
impl ItemPart for VisRepair {
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let damage = event.stack.damage();
        if damage == 0 || !mends_in(event.slot) {
            return;
        }
        let Some(player) = host.acting_player() else {
            return;
        };
        let Some(age) = player.entity().tick_count(&*host) else {
            return;
        };
        let Some(left) = mended(&event.stack.enchantments(), damage, age) else {
            return;
        };
        // A data pack may add other mods' items to the tag.
        if !event.stack.item().id(&*host).starts_with(NAMESPACE) {
            return;
        }
        let Some(at) = player.entity().position(&*host) else {
            return;
        };
        // As in the original, a creative player's gear takes the vis but does not mend.
        if !aura::draw_vis(host, at, MEND_VIS, true) || player.is_creative(&*host) == Some(true) {
            return;
        }
        let place = ItemPlace::PlayerSlot {
            player: player.uuid(),
            slot: event.slot,
        };
        let done = host.transaction(|host, tx| {
            let edited = place.edit(host, tx, |stack| stack.set_damage(left));
            if edited { Ok(()) } else { Err(()) }
        });
        if done.is_err() {
            log::error!("gear was not mended in slot {}", event.slot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn power(attribute: &str) -> f64 {
        let mut powers = BOOT_POWERS.iter();
        powers.find(|(name, _)| *name == attribute).unwrap().1
    }

    #[test]
    fn the_boots_work_only_when_worn_and_not_while_flying() {
        assert!(boots_work(Some(BOOTS), false));
        assert!(!boots_work(Some(BOOTS), true));
        assert!(!boots_work(Some("minecraft:iron_boots"), false));
        assert!(!boots_work(None, false));
    }

    #[test]
    fn haste_is_told_who_flies_on_each_side() {
        let mut flyers = Flyers::new();
        flyers.note(7, true);
        flyers.note(7, true);
        flyers.note(8, false);
        assert!(flyers.flies(LoopSide::Server, 7));
        assert!(!flyers.flies(LoopSide::Server, 8));
        assert!(!flyers.flies(LoopSide::Client, 7));
        flyers.client = Some(8);
        assert!(flyers.flies(LoopSide::Client, 8));
        flyers.note(7, false);
        assert!(!flyers.flies(LoopSide::Server, 7));
    }

    /// What the enchantment file adds to an attribute at a level.
    fn haste_adds(attribute: &str, level: u32) -> f64 {
        let file = include_str!("../../../../content/data/thaumrust_3/enchantment/haste.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        let effects = file["effects"]["minecraft:attributes"].as_array().unwrap();
        let effect = effects.iter().find(|e| e["attribute"] == attribute);
        let amount = &effect.unwrap()["amount"];
        let part = |name: &str| amount[name].as_f64().unwrap();
        part("base") + part("per_level_above_first") * f64::from(level - 1)
    }

    #[test]
    fn haste_on_the_boots_adds_what_the_original_did() {
        for level in 1..=3 {
            let total = |attribute| {
                beside_haste(attribute, power(attribute), level) + haste_adds(attribute, level)
            };
            let bonus = 0.007 * f64::from(level);
            let walking = 0.1 + total("minecraft:movement_speed");
            assert!((walking - (0.155 + bonus)).abs() < 1e-9);
            let air = 0.02 * (1.0 + total(AIR_SPEED));
            assert!((air - (0.033 + bonus * 0.66)).abs() < 1e-9);
        }
        let step = "minecraft:step_height";
        assert_eq!(beside_haste(step, power(step), 3), power(step));
        assert_eq!(
            beside_haste(AIR_SPEED, power(AIR_SPEED), 0),
            power(AIR_SPEED)
        );
    }

    #[test]
    fn the_boots_are_rare_enchantable_and_have_no_repair_material() {
        let item = include_str!(
            "../../../../content/data/thaumrust_3/horizon/item/boots_of_the_traveller.json"
        );
        let item: serde_json::Value = serde_json::from_str(item).unwrap();
        let parts = &item["components"];
        assert_eq!(item["rarity"], "rare");
        assert_eq!(parts["minecraft:enchantable"]["value"], 25);
        assert_eq!(parts["minecraft:max_damage"], 350);
        assert!(parts["!minecraft:repairable"].is_object());
        let layer = &parts["minecraft:equippable"]["asset_id"];
        assert_eq!(layer, "thaumrust_3:bootstraveler");
    }

    #[test]
    fn air_speed_is_0_033_instead_of_0_02() {
        let worn = 1.0 + power(AIR_SPEED);
        assert!((quicker(0.02, worn) - 0.033).abs() < 1e-6);
        assert!((quicker(0.02, 1.0) - 0.02).abs() < 1e-9);
    }

    #[test]
    fn walking_step_and_jump_reach_the_originals_values() {
        assert!((0.1 + power("minecraft:movement_speed") - 0.155).abs() < 1e-9);
        assert!((0.6 + power("minecraft:step_height") - 1.0).abs() < 1e-9);
        assert!((0.42 + power("minecraft:jump_strength") - 0.695).abs() < 1e-9);
    }

    /// The steady speed on the ground in water: the game's formula against the original's.
    #[test]
    fn wading_is_as_fast_as_the_originals() {
        let share = power("minecraft:water_movement_efficiency");
        let drag = 0.8 + (0.546 - 0.8) * share;
        let push = 0.02 + (0.155 - 0.02) * share;
        let original = 0.02 / (1.0 - 0.8 * 1.133);
        assert!((push / (1.0 - drag) - original).abs() < 0.005);
    }

    #[test]
    fn a_fall_shrinks_by_a_quarter_block_a_tick_and_never_below_zero() {
        assert_eq!(shorter_fall(12.0), Some(11.75));
        assert_eq!(shorter_fall(0.25), None);
        assert_eq!(shorter_fall(0.0), None);
    }
}
