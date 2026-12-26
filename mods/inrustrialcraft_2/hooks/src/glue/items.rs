//! Electric items, which wear by their charge, and the small things kept in an item's custom data.

use super::kit;
use ic2::energy::electric_item;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;

pub fn register(r: &mut dyn Registrar) {
    let battery = r.item_key(SU_BATTERY);
    r.item_part(battery, SingleUse);
    for name in ic2::energy::electric_item::NAMES {
        let id = format!("inrustrialcraft_2:{name}");
        let item = r.item_key(&id);
        r.item_part(item, Electric);
        r.item_capability(&rekkit_hooks::eu::EU_ITEM, &id, |_, place| {
            let handle: Box<dyn rekkit_hooks::eu::EuItem> = Box::new(EuHandle {
                place: place.clone(),
            });
            Some(handle)
        });
    }
}

/// An electric item's EU, through the stack its place holds (`kit::charge`, `kit::discharge`).
struct EuHandle {
    place: ItemPlace,
}

impl rekkit_hooks::eu::EuItem for EuHandle {
    fn charge(&self, host: &mut dyn ServerHost, energy: i32, tier: i32, simulate: bool) -> i32 {
        let Some(stack) = self.place.stack(host) else {
            return 0;
        };
        let mut slot = Some(stack);
        let took = match Game::new(host) {
            Some(game) => kit::charge(&game, &mut slot, energy, tier),
            None => return 0,
        };
        if took > 0 && !simulate {
            let Some(new) = slot else {
                return 0;
            };
            let _ = host.transaction(|host, tx| {
                Ok::<bool, ()>(self.place.edit(host, tx, |stack| *stack = new))
            });
        }
        took
    }

    fn discharge(&self, host: &mut dyn ServerHost, room: i32, tier: i32, simulate: bool) -> i32 {
        let Some(stack) = self.place.stack(host) else {
            return 0;
        };
        let mut slot = Some(stack);
        let gave = match Game::new(host) {
            Some(game) => kit::discharge(&game, &mut slot, room, tier, |_| None),
            None => return 0,
        };
        if gave > 0 && !simulate {
            let Some(new) = slot else {
                return 0;
            };
            let _ = host.transaction(|host, tx| {
                Ok::<bool, ()>(self.place.edit(host, tx, |stack| *stack = new))
            });
        }
        gave
    }
}

/// How much is left on the bar, from 0 to 1, in the colours of the game's own bar.
fn bar(left: f32) -> (i32, u32) {
    let left = left.clamp(0.0, 1.0);
    let width = (left * 13.0).round() as i32;
    let (red, green) = if left < 0.5 {
        (1.0, left * 2.0)
    } else {
        ((1.0 - left) * 2.0, 1.0)
    };
    let rgb = ((red * 255.0) as u32) << 16 | ((green * 255.0) as u32) << 8;
    (width, rgb)
}

/// The charge of an electric item, under its name.
pub fn lines(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = event.stack.item().id(host);
    if let Some(spec) = electric_item::spec(&id) {
        let charge = kit::charge_of(event.stack);
        let line = Text::literal(format!("{charge}/{} EU", spec.max_charge));
        event.lines.push((line, 0xAA_AAAA));
    }
}

struct Electric;

#[mod_api::horizon_part]
impl ItemPart for Electric {
    fn item_bar(&self, host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let id = event.stack.item().id(host).to_string();
        if let Some(spec) = electric_item::spec(&id) {
            *event.bar = Some(bar(electric_item::bar(spec, kit::charge_of(event.stack))));
        }
    }
}

pub fn flag(item: &ItemStack, key: &str) -> bool {
    bridge::custom_data(item)
        .get(key)
        .is_some_and(|value| value == "1")
}

pub fn set_flag(item: &mut ItemStack, key: &str, on: bool) {
    let value = if on { "1" } else { "0" };
    let entry = HashMap::from([(key.to_string(), value.to_string())]);
    bridge::set_custom_data(item, &entry, None);
}

/// Changes the item in the player's main hand.
pub fn change_held(game: &mut Game, change: impl FnOnce(&mut ItemStack)) {
    let Some(living) = kit::player(game) else {
        return;
    };
    let Some(mut item) = living.equipment(&*game.host, EquipmentSlot::MainHand) else {
        return;
    };
    change(&mut item);
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::MainHand, Some(item)) {
        log::error!("the held item was not changed: {error:?}");
    }
}

/// `ElectricItem#use`: takes `amount` from the tool in the player's hand, which the pack on their
/// back fills first; false, with nothing taken, if that is not enough.
pub fn spend(game: &mut Game, amount: i32) -> bool {
    if game.is_creative() {
        return true;
    }
    let Some(living) = kit::player(game) else {
        return false;
    };
    let Some(mut tool) = living.equipment(&*game.host, EquipmentSlot::MainHand) else {
        return false;
    };
    let Some(spec) = electric_item::spec(&game.item_id(tool.item())) else {
        return false;
    };
    let Some(mut charge) = fill_from_pack(game, &living, spec, kit::charge_of(&tool)) else {
        return false;
    };
    let enough = charge >= amount;
    if enough {
        charge -= amount;
        // `ElectricItem#use` fills the tool from the pack again after the use.
        let Some(refilled) = fill_from_pack(game, &living, spec, charge) else {
            return false;
        };
        charge = refilled;
    }
    kit::set_charge(&mut tool, charge);
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::MainHand, Some(tool)) {
        log::error!("the tool was not changed: {error:?}");
        return false;
    }
    enough
}

/// `ElectricItem#chargeFromArmor`: the pack on the chest fills a tool of its tier up to the maximum.
/// None if the pack could not be changed.
fn fill_from_pack(
    game: &mut Game,
    living: &LivingRef,
    spec: electric_item::Spec,
    charge: i32,
) -> Option<i32> {
    let Some(mut pack) = living.equipment(&*game.host, EquipmentSlot::Chest) else {
        return Some(charge);
    };
    let Some(worn) = electric_item::spec(&game.item_id(pack.item())) else {
        return Some(charge);
    };
    if !worn.provides || worn.tier < spec.tier {
        return Some(charge);
    }
    let held = kit::charge_of(&pack);
    let gives = (spec.max_charge - charge).clamp(0, held);
    if gives == 0 {
        return Some(charge);
    }
    kit::set_charge(&mut pack, held - gives);
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::Chest, Some(pack)) {
        log::error!("the pack was not changed: {error:?}");
        return None;
    }
    Some(charge + gives)
}

const SU_BATTERY: &str = "inrustrialcraft_2:single_use_battery";
const HOTBAR: usize = 9;
const SU_TIER: i32 = 1;
const SU_CAPACITY: i32 = 1000;

/// `ItemBatterySU.a`: right-click charges the electric items in the hotbar (not the battery
/// itself) by up to 1000 EU in all; the battery is used up if anything took energy.
struct SingleUse;

#[mod_api::horizon_part]
impl ItemPart for SingleUse {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let mut energy = SU_CAPACITY;
        for slot in 0..HOTBAR {
            let Some(stack) = game.slot(slot) else {
                continue;
            };
            let Some(mut item) = game.engine(&stack) else {
                continue;
            };
            let id = game.item_id(item.item());
            let Some(spec) =
                electric_item::spec(&id).filter(|_| id != SU_BATTERY && item.count() == 1)
            else {
                continue;
            };
            let held = kit::charge_of(&item);
            let took = electric_item::charge(spec, held, energy, SU_TIER, true);
            if took == 0 {
                continue;
            }
            kit::set_charge(&mut item, held + took);
            let changed = game.stack(&item);
            game.set_slot(slot, Some(&changed));
            energy -= took;
        }
        if energy == SU_CAPACITY {
            return None;
        }
        game.consume_held();
        Some(InteractionResult::Success)
    }
}
