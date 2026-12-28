//! Lightning that strikes a player supercharges every normal gun they carry.

use crate::held_gun::{GRAVITY_GUN, SUPERCHARGED};
use mod_api::*;

const MAIN_SLOTS: u32 = 36;
const OFF_HAND_SLOT: u32 = 40;

/// Whether `id` in `slot` is a gun the bolt changes: the hotbar, the main inventory, the off hand.
fn charges(slot: u32, id: &str) -> bool {
    (slot < MAIN_SLOTS || slot == OFF_HAND_SLOT) && id == GRAVITY_GUN
}

/// `gun` as a supercharged one, its name and other components kept.
fn supercharged(gun: &ItemStack, item: ItemKey) -> Option<ItemStack> {
    let mut stack = ItemStack::new(item, gun.count())?;
    if let Some(components) = gun.components()
        && let Err(error) = stack.set_components(components.as_nbt().clone())
    {
        log::error!("a struck gun stays as it is, its components do not carry over: {error:?}");
        return None;
    }
    Some(stack)
}

/// The engine asks this for what is within 3 blocks of the bolt and up to 9 above it. The strike
/// itself goes on: the player is still hurt.
pub fn entity_struck_by_lightning(
    host: &mut dyn ServerHost,
    event: &mut EntityStruckByLightningEvent,
) {
    let Some(player) = host
        .living(event.entity)
        .and_then(|living| living.player(&*host))
    else {
        return;
    };
    let guns: Vec<(u32, ItemStack)> = player
        .inventory_slots(&*host)
        .unwrap_or_default()
        .into_iter()
        .filter(|(slot, stack)| charges(*slot, &stack.item().id(&*host)))
        .collect();
    if guns.is_empty() {
        return;
    }
    let item = Identifier::parse(SUPERCHARGED)
        .ok()
        .and_then(|id| host.item_key(&id));
    let Some(item) = item else {
        return;
    };
    for (slot, gun) in guns {
        if let Some(stack) = supercharged(&gun, item)
            && let Err(error) = player.set_inventory_slot(host, slot, Some(stack))
        {
            log::warn!("the gun in slot {slot} was not supercharged: {error:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_normal_guns_in_the_carried_slots_change() {
        assert!(charges(0, GRAVITY_GUN));
        assert!(charges(35, GRAVITY_GUN));
        assert!(charges(40, GRAVITY_GUN));
        assert!(!charges(36, GRAVITY_GUN));
        assert!(!charges(39, GRAVITY_GUN));
        assert!(!charges(41, GRAVITY_GUN));
        assert!(!charges(0, SUPERCHARGED));
        assert!(!charges(0, "minecraft:iron_ingot"));
    }
}
