//! The pranks with what a player carries: all of it in another order, a broken tool at his feet,
//! his things thrown away, and the bane of arthropods on something it is no use on.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::enchant::pranks::items::{
    ARMOUR, BANE, BANE_LEVEL, Costs, MAIN, POWER, TOOLS, is_thrown, shuffle, takes_bane,
};

use crate::enchant::registry::Actions;
use crate::paint::paint_brush::number;

pub const PRANKS: Actions = &[
    ("inventory-shuffle", shuffle_inventory),
    ("useless-tool", useless_tool),
    ("disarm", disarm),
    ("bane", bane),
];

/// What the game's own table gives.
const OFFERED: &str = "minecraft:in_enchanting_table";
const ENCHANTMENTS: &str = "minecraft:enchantments";
/// The ticks before the broken tool can be picked up.
const PICKUP_DELAY: u32 = 10;

/// How many menus each player has open: a new one may be told of before the last one is closed.
static MENUS: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());

fn menus() -> MutexGuard<'static, BTreeMap<u128, u32>> {
    MENUS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn menu_opened(player: u128) {
    *menus().entry(player).or_default() += 1;
}

pub fn menu_closed(player: u128) {
    let mut menus = menus();
    if let Some(open) = menus.get_mut(&player) {
        *open -= 1;
        if *open == 0 {
            menus.remove(&player);
        }
    }
}

pub fn server_stopped() {
    menus().clear();
}

/// Not while another menu than his own inventory is open.
fn shuffle_inventory(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    if menus().contains_key(&player.uuid()) {
        return false;
    }
    let Some(carried) = player.inventory_slots(&*host) else {
        return false;
    };
    let mut before = vec![None; MAIN as usize];
    for (slot, stack) in carried {
        if let Some(before) = before.get_mut(slot as usize) {
            *before = Some(stack);
        }
    }
    let mut after = before.clone();
    let Some(level) = player.level(&*host) else {
        return false;
    };
    let done = level.with_random(host, |random| {
        shuffle(&mut after, |bound| {
            random.next_int_bound(bound).unwrap_or(0)
        });
    });
    if done.is_none() {
        return false;
    }
    for (slot, stack) in (0..).zip(after) {
        if let Err(error) = player.set_inventory_slot(host, slot, stack) {
            log::warn!("no shuffle, slot {slot} is not changed: {error:?}");
            for (slot, stack) in (0..slot).zip(before) {
                if let Err(error) = player.set_inventory_slot(host, slot, stack) {
                    log::error!("slot {slot} is not put back: {error:?}");
                }
            }
            return false;
        }
    }
    true
}

fn useless_tool(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    drop_useless_tool(host, player).is_some()
}

fn drop_useless_tool(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    let level = player.level(&*host)?;
    let at = player.entity().position(&*host)?;
    let below = |host: &mut dyn ServerHost, bound: usize| {
        let drawn = level.with_random(host, |random| random.next_int_bound(bound as i32).ok());
        Some(drawn.flatten()? as usize)
    };
    let drawn = below(host, TOOLS.len())?;
    let item = host.item_key(&Identifier::parse(TOOLS[drawn]).ok()?)?;
    let mut possible = enchantments(&*host, item);
    if possible.is_empty() {
        return None;
    }
    let drawn = below(host, possible.len())?;
    let (enchantment, most) = possible.swap_remove(drawn);
    let given = below(host, most as usize)? as i32 + 1;

    let mut tool = ItemStack::new(item, 1)?;
    let wear = component(&*host, &tool, "minecraft:max_damage")?;
    enchant(&mut tool, &enchantment, given)?;
    tool.set_damage(wear.try_into().ok()?);
    let off = level.with_random(host, |random| [(); 3].map(|()| random.next_float()))?;
    let [x, y, z] = std::array::from_fn(|i| at[i] + f64::from(off[i] * 0.7 + 0.15));
    match level.spawn_item(host, x, y, z, tool, PICKUP_DELAY) {
        Ok(dropped) => dropped.map(|_| ()),
        Err(error) => {
            log::warn!("no useless tool: {error:?}");
            None
        }
    }
}

/// What an enchanting table of the original could give the item, each with its highest level.
fn enchantments(host: &dyn ServerHost, item: ItemKey) -> Vec<(String, i32)> {
    let known = host.enchantments().into_iter().map(|known| known.id);
    let level = |id: &str| {
        let entry = host.registry_entry("minecraft:enchantment", id)?;
        if host.registry_entry_in_tag(&entry, OFFERED) != Some(true)
            || !host.enchantment_supports(id, item)
        {
            return None;
        }
        let (namespace, path) = id.split_once(':')?;
        let file = Identifier::parse(&format!("{namespace}:enchantment/{path}.json")).ok()?;
        let file = host.resource(PackType::ServerData, &file)?;
        costs(&file)?.level_at(POWER)
    };
    known
        .filter_map(|id| level(&id).map(|level| (id, level)))
        .collect()
}

fn costs(file: &[u8]) -> Option<Costs> {
    let file: serde_json::Value = serde_json::from_slice(file).ok()?;
    Costs::read(|path| file.pointer(path)?.as_i64())
}

/// The stack had no enchantments.
fn enchant(stack: &mut ItemStack, enchantment: &str, level: i32) -> Option<()> {
    let mut levels = Compound::default();
    levels.insert(enchantment.into(), Tag::Int(level));
    let mut patch = Compound::default();
    patch.insert(ENCHANTMENTS.into(), Tag::Compound(levels));
    let done = stack.apply_components(&patch);
    done.inspect_err(|error| log::warn!("{enchantment} is not put on: {error:?}"))
        .ok()
}

/// A number the stack or its item has.
fn component(host: &dyn Host, stack: &ItemStack, name: &str) -> Option<i32> {
    let value = ItemResource::of(stack).value(host, &ComponentId::new(name)?)?;
    let mut read = Compound::default();
    read.insert(name.into(), value);
    number(&read, name)
}

fn disarm(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let held = player.selected_slot(&*host).map(|slot| slot as u32);
    let mut any = false;
    for slot in ARMOUR.chain(held) {
        any |= throw_one(host, player, slot).is_some();
    }
    any
}

/// One of the items in the slot, half of the time.
fn throw_one(host: &mut dyn ServerHost, player: PlayerRef, slot: u32) -> Option<()> {
    let slots = player.inventory_slots(&*host)?;
    let (_, stack) = slots.into_iter().find(|(at, _)| *at == slot)?;
    let level = player.level(&*host)?;
    let drawn = level.with_random(host, |random| random.next_float())?;
    if !is_thrown(drawn) {
        return None;
    }
    let mut one = stack.clone();
    one.set_count(1).ok()?;
    let left = stack.clone().shrink(1);
    if let Err(error) = player.set_inventory_slot(host, slot, left) {
        log::warn!("slot {slot} keeps its stack: {error:?}");
        return None;
    }
    match player.drop_stack(host, one, false) {
        Ok(None) => Some(()),
        refused => {
            log::debug!("nothing is thrown from slot {slot}: {refused:?}");
            if let Err(error) = player.set_inventory_slot(host, slot, Some(stack)) {
                log::error!("slot {slot} is not put back: {error:?}");
            }
            None
        }
    }
}

fn bane(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let slots = player.inventory_slots(&*host).unwrap_or_default();
    let found = slots.into_iter().find(|(slot, stack)| {
        let most = component(&*host, stack, "minecraft:max_stack_size").unwrap_or(1);
        let wears_out = component(&*host, stack, "minecraft:max_damage").is_some();
        *slot < MAIN && takes_bane(most, wears_out, !stack.enchantments().is_empty())
    });
    let Some((slot, mut stack)) = found else {
        return false;
    };
    if enchant(&mut stack, BANE, BANE_LEVEL).is_none() {
        return false;
    }
    let done = player.set_inventory_slot(host, slot, Some(stack));
    done.inspect_err(|error| log::warn!("no bane in slot {slot}: {error:?}"))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_menu_may_open_before_the_last_one_closes() {
        let player = 0x0dd1;
        let open = || menus().contains_key(&player);
        menu_closed(player);
        assert!(!open());
        menu_opened(player);
        menu_opened(player);
        menu_closed(player);
        assert!(open());
        menu_closed(player);
        assert!(!open());
    }

    #[test]
    fn costs_are_read_from_the_file() {
        let file =
            include_bytes!("../../../../content/data/openblocks/enchantment/last_stand.json");
        assert_eq!(costs(file).unwrap().level_at(POWER), Some(2));
        assert_eq!(costs(b"{}"), None);
        assert_eq!(costs(b""), None);
    }
}
