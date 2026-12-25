//! Electric items, which wear by their charge, and the small things kept in an item's custom data.

use super::kit;
use ic2::energy::electric_item;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;

pub fn register(r: &mut dyn Registrar) {
    for name in ic2::energy::electric_item::NAMES {
        let item = r.item_key(&format!("industrialcraft_2:{name}"));
        r.item_part(item, Electric);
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
    let mut charge = kit::charge_of(&tool);
    if let Some(mut pack) = living.equipment(&*game.host, EquipmentSlot::Chest)
        && let Some(worn) = electric_item::spec(&game.item_id(pack.item()))
        && worn.provides
        && worn.tier >= spec.tier
    {
        let held = kit::charge_of(&pack);
        let gives = (spec.max_charge - charge).clamp(0, held);
        if gives > 0 {
            charge += gives;
            kit::set_charge(&mut pack, held - gives);
            if let Err(error) = living.set_equipment(game.host, EquipmentSlot::Chest, Some(pack)) {
                log::error!("the pack was not changed: {error:?}");
                return false;
            }
        }
    }
    let enough = charge >= amount;
    kit::set_charge(&mut tool, if enough { charge - amount } else { charge });
    if let Err(error) = living.set_equipment(game.host, EquipmentSlot::MainHand, Some(tool)) {
        log::error!("the tool was not changed: {error:?}");
        return false;
    }
    enough
}
