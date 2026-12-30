//! What a golem fetches, takes and delivers: pure rules over slot lists.
//!
//! A container is given as the list of slots the golem may use: both halves of a double chest one after the
//! other, or only the slots of the touched side of a sided container.

use super::state::{Core, GolemKind, GolemState};
use crate::marker::stone_slot_color;
use rekkit_core::inventory::ItemStack;

/// A slot list, of a container or of a golem's filter.
pub type Slots = [Option<ItemStack>];

/// Empty phials a tallow golem would like to have, whatever it can hold.
pub const PHIALS_WANTED: u32 = 64;

fn same_kind(a: &ItemStack, b: &ItemStack) -> bool {
    a.item_id == b.item_id && a.damage == b.damage
}

/// Same item with the same data; an empty stack matches nothing.
pub fn same_item(found: &ItemStack, wanted: &ItemStack) -> bool {
    found.count > 0 && same_kind(found, wanted) && found.extra == wanted.extra
}

/// How many of an item the filter names in all its slots. As in the original this does not look at the item's data.
pub fn amount_wanted(filter: &Slots, stack: &ItemStack) -> u32 {
    let named = filter.iter().flatten().filter(|f| same_kind(f, stack));
    named.map(|f| f.count).sum()
}

/// Whether the filter lets a stack through; an empty one lets everything.
pub fn lets_through(filter: &Slots, stack: &ItemStack) -> bool {
    filter.iter().all(Option::is_none) || amount_wanted(filter, stack) > 0
}

/// What the home container lacks: the first filtered stack it is short of, with the number still missing. With
/// `any_amount` it is every filtered stack, uncounted, even when there is no container (`home` is None).
pub fn missing_items(filter: &Slots, any_amount: bool, home: Option<&Slots>) -> Vec<ItemStack> {
    if any_amount {
        return filter.iter().flatten().cloned().collect();
    }
    let Some(home) = home else {
        return Vec::new();
    };
    let short = filter.iter().flatten().find_map(|wanted| {
        let there = home.iter().flatten().filter(|s| same_item(s, wanted));
        let found: u32 = there.map(|s| s.count).sum();
        let total = amount_wanted(filter, wanted);
        if found >= total {
            return None;
        }
        // An item named in two slots: once this slot's own amount is there, the original asks for zero or fewer.
        // The rest of the total is what it means to fetch.
        let count = match wanted.count.saturating_sub(found) {
            0 => total - found,
            own => own,
        };
        Some(ItemStack {
            count,
            ..wanted.clone()
        })
    });
    short.into_iter().collect()
}

/// The empty phials a tallow golem goes for, given its work slot.
pub fn missing_phials(slot: Option<&ItemStack>, empty_phial: &ItemStack) -> ItemStack {
    let held = slot.filter(|s| same_kind(s, empty_phial));
    ItemStack {
        count: PHIALS_WANTED.saturating_sub(held.map_or(0, |s| s.count)),
        ..empty_phial.clone()
    }
}

/// An item to fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub stack: ItemStack,
    /// The marker colours it may come from, -1 for any. The golem walks by the first one only; an item named in
    /// several slots may be taken by the others from a container it already stands beside.
    pub colors: Vec<i8>,
}

/// What a clay golem goes for, in the order it tries: the first order some marked container can serve.
pub fn supply_orders(golem: &GolemState, home: Option<&Slots>) -> Vec<Order> {
    if !golem.kind.has_toggle() {
        return Vec::new();
    }
    missing_items(golem.filter(), golem.toggle, home)
        .into_iter()
        .map(|stack| Order {
            colors: colors_naming(golem, &stack),
            stack,
        })
        .collect()
}

/// The colours of the filter slots that name this item, each once.
fn colors_naming(golem: &GolemState, stack: &ItemStack) -> Vec<i8> {
    let slots = golem.filter().iter().enumerate();
    let naming = slots.filter(|(_, f)| f.as_ref().is_some_and(|f| same_item(stack, f)));
    each_once(naming.map(|(slot, _)| golem.slot_color(slot)))
}

fn each_once(colors: impl Iterator<Item = i8>) -> Vec<i8> {
    let mut out = Vec::new();
    for color in colors {
        if !out.contains(&color) {
            out.push(color);
        }
    }
    out
}

/// The slot of a marked container to take an ordered item from, and how many.
pub fn take_supply(
    container: &Slots,
    wanted: &ItemStack,
    any_amount: bool,
    carry_space: u32,
) -> Option<(usize, u32)> {
    let most = if any_amount { 64 } else { wanted.count };
    first_slot(container, most.min(carry_space), |s| same_item(s, wanted))
}

/// The slot of its home container a stone golem empties next, and how many it takes.
pub fn take_from_home(home: &Slots, filter: &Slots, carry_space: u32) -> Option<(usize, u32)> {
    first_slot(home, carry_space, |s| lets_through(filter, s))
}

fn first_slot(slots: &Slots, most: u32, fits: impl Fn(&ItemStack) -> bool) -> Option<(usize, u32)> {
    slots.iter().enumerate().find_map(|(slot, stack)| {
        let stack = stack.as_ref().filter(|s| s.count > 0 && fits(s))?;
        Some((slot, stack.count.min(most))).filter(|(_, count)| *count > 0)
    })
}

/// The marker colours a stone golem may bring its load to, -1 for any; empty when it has no load or nowhere to
/// bring it.
pub fn delivery_colors(golem: &GolemState) -> Vec<i8> {
    let Some(carried) = &golem.carried else {
        return Vec::new();
    };
    match golem.kind {
        GolemKind::Stone => vec![golem.color],
        GolemKind::AdvancedStone if golem.filter().iter().any(Option::is_some) => {
            colors_naming(golem, carried)
        }
        GolemKind::AdvancedStone => {
            let colors = std::array::from_fn(|slot| golem.slot_color(slot));
            each_once((0..colors.len()).filter_map(|slot| stone_slot_color(&colors, slot, false)))
        }
        _ => Vec::new(),
    }
}

/// Whether a gathering golem goes for a dropped stack. It adds only whole stacks to what it carries; with empty
/// hands it goes for a stack of any size.
pub fn picks_up(golem: &GolemState, dropped: &ItemStack) -> bool {
    let named = golem.core != Core::Intelligence || lets_through(golem.filter(), dropped);
    let fits = golem
        .carried
        .as_ref()
        .is_none_or(|held| same_item(held, dropped) && dropped.count <= golem.carry_space());
    dropped.count > 0 && named && fits
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekkit_core::grid::BlockPos;
    use rekkit_core::side::Direction;

    const COBBLE: &str = "minecraft:cobblestone";
    const DIRT: &str = "minecraft:dirt";
    const SAND: &str = "minecraft:sand";

    fn some(id: &str, count: u32) -> Option<ItemStack> {
        Some(ItemStack::new(id, count))
    }

    fn named(id: &str, count: u32, extra: &str) -> Option<ItemStack> {
        let mut stack = ItemStack::new(id, count);
        stack.extra = Some(extra.to_owned());
        Some(stack)
    }

    fn golem(kind: GolemKind, core: Core, filter: &[Option<ItemStack>]) -> GolemState {
        let home = BlockPos(0, 64, 0);
        let mut golem = GolemState::new(kind, core, home, Direction::Up);
        for (slot, stack) in filter.iter().enumerate() {
            assert!(golem.set_filter(slot, stack.clone()));
        }
        golem
    }

    /// Clicks a slot's colour round until it shows `color`.
    fn paint(golem: &mut GolemState, slot: usize, color: i8) {
        for _ in 0..17 {
            if golem.slot_color(slot) == color {
                return;
            }
            golem.cycle_slot_color(slot, true);
        }
        panic!("no colour {color}");
    }

    #[test]
    fn a_short_container_lacks_the_rest() {
        let filter = [some(COBBLE, 20)];
        let home = [some(COBBLE, 5), None, some(DIRT, 64), some(COBBLE, 3)];
        let missing = missing_items(&filter, false, Some(&home));
        assert_eq!(missing, [ItemStack::new(COBBLE, 12)]);
        let empty = missing_items(&filter, false, Some(&[None, None]));
        assert_eq!(empty, [ItemStack::new(COBBLE, 20)]);
    }

    #[test]
    fn an_exact_or_full_container_lacks_nothing() {
        let filter = [some(COBBLE, 20)];
        assert!(missing_items(&filter, false, Some(&[some(COBBLE, 20)])).is_empty());
        let full = vec![some(COBBLE, 64); 27];
        assert!(missing_items(&filter, false, Some(&full)).is_empty());
    }

    #[test]
    fn both_halves_of_a_double_chest_count() {
        let filter = [some(COBBLE, 64)];
        let mut chest = vec![None; 54];
        chest[3] = some(COBBLE, 30);
        chest[50] = some(COBBLE, 30);
        let missing = missing_items(&filter, false, Some(&chest));
        assert_eq!(missing, [ItemStack::new(COBBLE, 4)]);
        chest[53] = some(COBBLE, 4);
        assert!(missing_items(&filter, false, Some(&chest)).is_empty());
    }

    #[test]
    fn only_the_first_short_item_is_asked_for() {
        let filter = [some(COBBLE, 4), None, some(DIRT, 8), some(SAND, 2)];
        let home = [some(COBBLE, 4)];
        let missing = missing_items(&filter, false, Some(&home));
        assert_eq!(missing, [ItemStack::new(DIRT, 8)]);
    }

    #[test]
    fn any_amount_asks_for_every_item_uncounted() {
        let filter = [some(COBBLE, 1), None, some(DIRT, 8)];
        let all = [ItemStack::new(COBBLE, 1), ItemStack::new(DIRT, 8)];
        let full = [some(COBBLE, 64), some(DIRT, 64)];
        assert_eq!(missing_items(&filter, true, Some(&full)), all);
        assert_eq!(missing_items(&filter, true, None), all);
        assert!(missing_items(&filter, false, None).is_empty());
        assert!(missing_items(&[None], true, None).is_empty());
    }

    #[test]
    fn an_item_named_twice_wants_the_sum() {
        let filter = [some(COBBLE, 10), some(COBBLE, 10)];
        let lacks = |there| {
            let missing = missing_items(&filter, false, Some(&[some(COBBLE, there)]));
            missing.first().map(|s| s.count)
        };
        assert_eq!(lacks(4), Some(6));
        assert_eq!(lacks(10), Some(10));
        assert_eq!(lacks(12), Some(8));
        assert_eq!(lacks(20), None);
    }

    #[test]
    fn data_and_damage_make_another_item() {
        let filter = [named(COBBLE, 5, "a")];
        let home = [some(COBBLE, 64), named(COBBLE, 2, "a")];
        assert_eq!(missing_items(&filter, false, Some(&home))[0].count, 3);
        let mut worn = ItemStack::new(COBBLE, 1);
        worn.damage = 1;
        assert!(!same_item(&worn, &ItemStack::new(COBBLE, 1)));
        assert!(!lets_through(&filter, &worn));
        // What may leave the home container goes by item and damage alone.
        assert!(lets_through(&filter, &ItemStack::new(COBBLE, 1)));
    }

    #[test]
    fn a_plain_clay_golem_fetches_by_its_one_color() {
        let mut clay = golem(GolemKind::Clay, Core::Basic, &[some(COBBLE, 20)]);
        clay.color = 3;
        let order = |count| Order {
            stack: ItemStack::new(COBBLE, count),
            colors: vec![3],
        };
        let home = [some(COBBLE, 15)];
        assert_eq!(supply_orders(&clay, Some(&home)), [order(5)]);
        clay.toggle = true;
        assert_eq!(supply_orders(&clay, Some(&home)), [order(20)]);
        let stone = golem(GolemKind::Stone, Core::Basic, &[some(COBBLE, 1)]);
        assert!(supply_orders(&stone, Some(&[])).is_empty());
    }

    #[test]
    fn an_advanced_clay_golem_fetches_each_item_by_its_slots_color() {
        let ids = ["t:a", "t:b", "t:c", "t:d", "t:e", "t:f"];
        let filter = ids.map(|id| some(id, 4));
        let mut clay = golem(GolemKind::AdvancedClay, Core::Basic, &filter);
        clay.color = 9;
        for slot in 0..5 {
            paint(&mut clay, slot, slot as i8 * 3);
        }
        for (slot, color) in [0, 3, 6, 9, 12, -1].into_iter().enumerate() {
            let orders = supply_orders(&clay, Some(&filter[..slot]));
            assert_eq!(orders.len(), 1);
            assert_eq!(orders[0].stack.item_id, ids[slot]);
            assert_eq!(orders[0].colors, [color]);
        }
        assert!(supply_orders(&clay, Some(&filter)).is_empty());
        clay.toggle = true;
        assert_eq!(supply_orders(&clay, Some(&filter)).len(), 6);
    }

    #[test]
    fn an_item_in_two_slots_has_both_colors() {
        let filter = [some(COBBLE, 4), some(COBBLE, 4)];
        let mut clay = golem(GolemKind::AdvancedClay, Core::Basic, &filter);
        paint(&mut clay, 0, 7);
        paint(&mut clay, 1, 2);
        assert_eq!(supply_orders(&clay, Some(&[]))[0].colors, [7, 2]);
        paint(&mut clay, 1, 7);
        assert_eq!(supply_orders(&clay, Some(&[]))[0].colors, [7]);
    }

    #[test]
    fn a_trip_takes_the_least_of_need_stack_and_space() {
        let chest = [None, some(DIRT, 9), some(COBBLE, 40), some(COBBLE, 64)];
        let cobble = |count| ItemStack::new(COBBLE, count);
        assert_eq!(take_supply(&chest, &cobble(5), false, 16), Some((2, 5)));
        assert_eq!(take_supply(&chest, &cobble(24), false, 16), Some((2, 16)));
        assert_eq!(take_supply(&chest, &cobble(1), true, 16), Some((2, 16)));
        assert_eq!(take_supply(&chest, &cobble(1), true, 99), Some((2, 40)));
        assert_eq!(take_supply(&chest, &cobble(5), false, 0), None);
        let sand = ItemStack::new(SAND, 5);
        assert_eq!(take_supply(&chest, &sand, true, 16), None);
    }

    #[test]
    fn a_stone_golem_takes_what_its_filter_names_or_everything() {
        let home = [None, some(DIRT, 9), some(COBBLE, 40)];
        assert_eq!(take_from_home(&home, &[some(COBBLE, 1)], 16), Some((2, 16)));
        assert_eq!(take_from_home(&home, &[None, None], 16), Some((1, 9)));
        assert_eq!(take_from_home(&home, &[some(SAND, 1)], 16), None);
    }

    #[test]
    fn a_plain_stone_golem_delivers_to_its_one_color() {
        let mut stone = golem(GolemKind::Stone, Core::Basic, &[some(COBBLE, 1)]);
        stone.color = 5;
        assert!(delivery_colors(&stone).is_empty());
        stone.carried = some(COBBLE, 16);
        assert_eq!(delivery_colors(&stone), [5]);
    }

    #[test]
    fn an_advanced_stone_golem_delivers_each_item_to_its_slots_color() {
        let ids = ["t:a", "t:b", "t:c", "t:d", "t:e", "t:f"];
        let filter = ids.map(|id| some(id, 1));
        let mut stone = golem(GolemKind::AdvancedStone, Core::Basic, &filter);
        for slot in 0..5 {
            paint(&mut stone, slot, 15 - slot as i8);
        }
        for (id, color) in ids.into_iter().zip([15, 14, 13, 12, 11, -1]) {
            stone.carried = some(id, 8);
            assert_eq!(delivery_colors(&stone), [color]);
        }
        stone.carried = some(COBBLE, 8);
        assert!(delivery_colors(&stone).is_empty());
    }

    #[test]
    fn an_advanced_stone_golem_without_a_filter_uses_the_colors_set() {
        let mut stone = golem(GolemKind::AdvancedStone, Core::Basic, &[]);
        stone.carried = some(COBBLE, 8);
        assert_eq!(delivery_colors(&stone), [-1]);
        paint(&mut stone, 1, 4);
        paint(&mut stone, 3, 0);
        paint(&mut stone, 5, 4);
        assert_eq!(delivery_colors(&stone), [4, 0]);
    }

    #[test]
    fn a_wood_golem_sorts_only_with_the_intelligence_core() {
        let filter = [some(COBBLE, 1), some(DIRT, 1)];
        let smart = golem(GolemKind::Wood, Core::Intelligence, &filter);
        let sand = ItemStack::new(SAND, 3);
        assert!(picks_up(&smart, &ItemStack::new(COBBLE, 3)));
        assert!(picks_up(&smart, &ItemStack::new(DIRT, 64)));
        assert!(!picks_up(&smart, &sand));
        let blank = golem(GolemKind::Wood, Core::Intelligence, &[]);
        assert!(picks_up(&blank, &sand));
        let plain = golem(GolemKind::Wood, Core::Basic, &[]);
        assert!(picks_up(&plain, &sand));
    }

    #[test]
    fn a_loaded_wood_golem_adds_only_whole_stacks_of_the_same_item() {
        let mut wood = golem(GolemKind::Wood, Core::Basic, &[]);
        wood.carried = some(COBBLE, 10);
        assert!(picks_up(&wood, &ItemStack::new(COBBLE, 6)));
        assert!(!picks_up(&wood, &ItemStack::new(COBBLE, 7)));
        assert!(!picks_up(&wood, &ItemStack::new(DIRT, 1)));
    }

    #[test]
    fn a_tallow_golem_wants_sixty_four_empty_phials() {
        let empty = ItemStack::new("t:phial", 1);
        let full = ItemStack::new("t:full_phial", 5);
        let held = ItemStack::new("t:phial", 3);
        assert_eq!(missing_phials(None, &empty).count, 64);
        assert_eq!(missing_phials(Some(&held), &empty).count, 61);
        assert_eq!(missing_phials(Some(&full), &empty).count, 64);
    }
}
