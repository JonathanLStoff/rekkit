//! Souls collected when a mob dies.

use mod_api::*;
use souls::shard::{self as rules, Pick, SEARCHED_SLOTS, Slot, Soul};

use crate::{shard, spawned_mobs};

const BLANK: &str = "oxidized_shards:blank_soul_shard";
const SOUL_STEALER: &str = "oxidized_shards:soul_stealer";

/// What a blast hurts with; the engine names a player for the ones they lit.
const EXPLOSIONS: [&str; 2] = ["minecraft:explosion", "minecraft:player_explosion"];

/// Attaches this module's parts.
pub fn register(_: &mut dyn Registrar) {}

/// A mob or player is about to die: a player's kill goes to one of their shards.
pub fn living_death(host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
    if host.entity_type_in_tag(event.kind, shard::GIVES_SOULS) {
        collect(host, event);
    }
    Flow::Continue
}

fn collect(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) -> Option<()> {
    let killer = killer(event.source.damage_type, event.source.causing)?;
    let living = host.living(host.entity(killer)?)?;
    let player = living.player(&*host)?;
    if spawned_mobs::is_cage_made(host, event.entity) {
        return None;
    }
    let stealer = living
        .enchantment_level(&*host, EquipmentSlot::MainHand, SOUL_STEALER)
        .unwrap_or(0);
    let gained = stealer.saturating_add(1);
    let soul = Soul::of_kill(event.kind);

    let held = player.inventory_slots(&*host)?;
    let slots = searched(
        held.iter()
            .map(|(slot, stack)| (*slot, seen(&*host, stack))),
    );
    let (index, pick) = rules::pick(&slots, &soul)?;
    let slot = u32::try_from(index).ok()?;
    let mut stack = held.into_iter().find(|(at, _)| *at == slot)?.1;

    if pick == Pick::Blank {
        let left = stack.count() - 1;
        let written = if left == 0 {
            player.set_inventory_slot(host, slot, None)
        } else {
            stack.set_count(left).ok()?;
            player.update_inventory_slot(host, slot, stack)
        };
        if let Err(error) = written {
            log::error!("{BLANK}: none was taken for a kill: {error:?}");
            return None;
        }
        return throw(host, player.entity(), shard::stack_of(&soul, gained)?);
    }

    if pick == Pick::Untyped && !shard::set_soul(&mut stack, &soul) {
        return None;
    }
    let damage = rules::add(shard::damage(&stack), gained);
    stack.set_damage(damage.unsigned_abs());
    if let Err(error) = player.update_inventory_slot(host, slot, stack) {
        log::error!("a kill's souls were not added: {error:?}");
    }
    Some(())
}

/// The entity a kill counts for: none if nobody caused it (0), and none for an explosion, whose
/// damage named nobody in 1.4.7.
fn killer(damage_type: &str, causing: i32) -> Option<u32> {
    if EXPLOSIONS.contains(&damage_type) {
        return None;
    }
    u32::try_from(causing).ok().filter(|id| *id != 0)
}

/// Drops the new shard at the player's feet, to be picked up at once.
fn throw(host: &mut dyn ServerHost, player: EntityRef, stack: ItemStack) -> Option<()> {
    let level = player.level(&*host)?;
    let [x, y, z] = player.position(&*host)?;
    if let Err(error) = level.spawn_item(host, x, y, z, stack, 0) {
        log::error!("a kill's new shard was not dropped: {error:?}");
    }
    Some(())
}

/// The stack as the search sees it.
fn seen(host: &dyn Host, stack: &ItemStack) -> Slot {
    if shard::is_shard(stack) {
        Slot::Shard(shard::read(stack))
    } else if stack.item().id(host) == BLANK {
        Slot::Blank
    } else {
        Slot::Other
    }
}

/// The searched slots in order, from the inventory's filled ones.
fn searched(held: impl Iterator<Item = (u32, Slot)>) -> Vec<Slot> {
    let mut slots = vec![Slot::Other; SEARCHED_SLOTS];
    for (at, slot) in held {
        if let Some(place) = slots.get_mut(at as usize) {
            *place = slot;
        }
    }
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_explosion_s_kill_is_nobody_s() {
        assert_eq!(killer("minecraft:player_explosion", 7), None);
        assert_eq!(killer("minecraft:explosion", 7), None);
        assert_eq!(killer("minecraft:player_attack", 7), Some(7));
        assert_eq!(killer("minecraft:arrow", 7), Some(7));
        assert_eq!(killer("minecraft:fall", 0), None);
    }

    #[test]
    fn empty_slots_keep_their_place() {
        let pig = Soul::of_kill("minecraft:pig");
        let held = [(3, Slot::Other), (9, Slot::Shard(Some(pig.clone())))];
        let slots = searched(held.into_iter());
        assert_eq!(rules::pick(&slots, &pig), Some((9, Pick::Same)));
    }

    #[test]
    fn later_slots_are_not_searched() {
        let held = [10, 35, 40].map(|at| (at, Slot::Blank));
        let slots = searched(held.into_iter());
        assert_eq!(slots, vec![Slot::Other; SEARCHED_SLOTS]);
    }
}
