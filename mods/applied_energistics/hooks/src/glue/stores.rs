//! What a network stores, in the game: the cells of its drives and chests, and the containers its storage buses face.

use super::{SIDES, item_of, name_of, ore, stack_of};
use ae::item::{Item, Stack};
use ae::network::Pos;
use ae::storage::{Cell, Kinds, Store, cell_bytes};
use mod_api::*;
use rekkit_hooks::{Game, bridge};

/// The data of a cell with something in it.
const CELL: &str = "cell";

/// The game, for stores that need it.
pub struct World<'a, 'g>(pub &'a mut Game<'g>);

impl Kinds for World<'_, '_> {
    fn same_type(&self, a: &Item, b: &Item) -> bool {
        a.id == b.id || ore(self.0, &a.id).is_some_and(|tag| ore(self.0, &b.id) == Some(tag))
    }

    fn max_stack(&self, item: &Item) -> i64 {
        i64::from(super::max_stack(self.0, &item.id))
    }

    fn storable(&self, item: &Item) -> bool {
        let cell = name_of(&item.id).is_some_and(|name| cell_bytes(name).is_some());
        !cell || !bridge::custom_data_text(item.extra.as_deref()).contains_key(CELL)
    }
}

/// The cell a stack is.
pub fn read_cell(id: &str, stack: &ItemStack) -> Option<Cell> {
    let bytes = cell_bytes(name_of(id)?)?;
    let data = bridge::custom_data(stack).remove(CELL);
    let mut cell: Cell = data
        .and_then(|text| ::serde_json::from_str(&text).ok())
        .unwrap_or_default();
    cell.bytes = bytes;
    Some(cell)
}

/// The stack of a cell that changed.
pub fn write_cell(cell: &Cell, stack: &ItemStack) -> Option<ItemStack> {
    let mut stack = stack.clone();
    if cell.is_blank() {
        bridge::remove_custom_data(&mut stack, CELL);
    } else {
        let text = ::serde_json::to_string(cell).ok()?;
        bridge::set_custom_data(&mut stack, &[(CELL.to_string(), text)].into(), None);
    }
    Some(stack)
}

/// A cell in a slot of a drive or chest.
pub struct Held {
    pub pos: Pos,
    pub slot: u32,
    stack: ItemStack,
    pub cell: Cell,
}

/// Reads the cells of these blocks; those that did not change are kept as they are.
pub fn refresh(game: &Game, held: &mut Vec<Held>, places: &[(Pos, i32, usize)]) {
    let mut old = std::mem::take(held);
    for &(pos, priority, slots) in places {
        for (slot, stack) in (0..).zip(game.item_slots(pos)).take(slots) {
            let Some(stack) = stack else { continue };
            let known = old
                .iter()
                .position(|h| h.pos == pos && h.slot == slot && h.stack == stack);
            let mut new = match known {
                Some(i) => old.swap_remove(i),
                None => {
                    let Some(cell) = read_cell(&game.item_id(stack.item()), &stack) else {
                        continue;
                    };
                    Held {
                        pos,
                        slot,
                        stack,
                        cell,
                    }
                }
            };
            new.cell.priority = priority;
            held.push(new);
        }
    }
}

/// Writes the cells that changed back into their slots; says whether any did.
pub fn flush(game: &mut Game, held: &mut [Held]) -> bool {
    let mut any = false;
    for h in held.iter_mut().filter(|h| h.cell.changed) {
        h.cell.changed = false;
        any = true;
        if game.item_slot(h.pos, h.slot).as_ref() != Some(&h.stack) {
            log::error!("the cell at {:?} moved while it was in use", h.pos);
            continue;
        }
        if let Some(stack) = write_cell(&h.cell, &h.stack)
            && game.set_item_slot(h.pos, h.slot, Some(stack.clone()))
        {
            h.stack = stack;
        }
    }
    any
}

/// The container a storage bus faces.
pub struct Outside {
    pos: Pos,
    side: Direction,
    priority: i32,
    filter: Vec<Item>,
    /// What each of its slots held when last looked at.
    slots: Vec<Option<Stack>>,
}

impl Outside {
    /// The container beside the bus at `bus`, on its side `side`.
    pub fn new(
        game: &mut Game,
        bus: Pos,
        side: usize,
        priority: i32,
        filter: Vec<Item>,
    ) -> Option<Self> {
        let mut out = Self {
            pos: ae::network::beside(bus, side),
            side: SIDES[side ^ 1],
            priority,
            filter,
            slots: Vec::new(),
        };
        out.look(game).then_some(out)
    }

    fn look(&mut self, game: &mut Game) -> bool {
        let slots = game.native_container_slots(self.pos, self.side);
        let found = slots.is_some();
        self.slots = slots
            .unwrap_or_default()
            .iter()
            .map(|view| view.stack.as_ref().map(stack_of))
            .collect();
        found
    }

    fn accepts(&self, world: &World, item: &Item) -> bool {
        self.filter.is_empty() || self.filter.iter().any(|f| world.same_type(f, item))
    }
}

impl<'a, 'g> Store<World<'a, 'g>> for Outside {
    fn priority(&self) -> i32 {
        self.priority
    }

    fn filter(&self) -> &[Item] {
        &self.filter
    }

    fn count(&self, _: &mut World<'a, 'g>, item: &Item) -> i64 {
        let same = self.slots.iter().flatten().filter(|s| s.item == *item);
        same.map(|s| s.count).sum()
    }

    fn list(&self, _: &mut World<'a, 'g>, into: &mut Vec<Stack>) {
        into.extend(self.slots.iter().flatten().cloned());
    }

    fn room(&self, world: &mut World<'a, 'g>, item: &Item, count: i64) -> i64 {
        if !self.accepts(world, item) {
            return 0;
        }
        put(world.0, self.pos, self.side, item, count, false)
    }

    fn insert(&mut self, world: &mut World<'a, 'g>, item: &Item, count: i64) -> i64 {
        if !self.accepts(world, item) {
            return 0;
        }
        let went = put(world.0, self.pos, self.side, item, count, true);
        self.look(world.0);
        went
    }

    fn extract(&mut self, world: &mut World<'a, 'g>, item: &Item, count: i64) -> i64 {
        let taken = take(world.0, self.pos, self.side, item, count);
        self.look(world.0);
        taken
    }
}

/// Puts items into a container by one of its sides, and says how many went; without `keep` it only asks.
pub fn put(game: &mut Game, pos: Pos, side: Direction, item: &Item, count: i64, keep: bool) -> i64 {
    let count = u32::try_from(count).unwrap_or(if count < 0 { 0 } else { u32::MAX });
    let Some(engine) = game.engine(&item_of(item, 1)) else {
        return 0;
    };
    let Some(items) = game.level.capability(game.host, &ITEMS, pos, Some(side)) else {
        return 0;
    };
    let resource = ItemResource::of(&engine);
    let mut left = count;
    let _ = game.host.transaction(|host, tx| {
        // Matching stacks first, then empty slots.
        for empty in [false, true] {
            for slot in 0..items.size(host) {
                if left > 0 && (items.amount(host, slot) == 0) == empty {
                    left -= items.insert(host, tx, slot, &resource, left).min(left);
                }
            }
        }
        if keep { Ok(()) } else { Err(()) }
    });
    i64::from(count - left)
}

/// Takes items out of a container by one of its sides, and says how many came.
pub fn take(game: &mut Game, pos: Pos, side: Direction, item: &Item, count: i64) -> i64 {
    let mut left = u32::try_from(count).unwrap_or(0);
    let slots = game.native_container_slots(pos, side).unwrap_or_default();
    for view in slots {
        if left > 0 && view.stack.is_some_and(|s| stack_of(&s).item == *item) {
            left -= game
                .native_extract_item(pos, side, view.slot, left)
                .min(left);
        }
    }
    count.max(0) - i64::from(left)
}

/// What the original's ore dictionary would call an item with these tags.
pub fn ore_name(tags: impl Iterator<Item = String>) -> Option<String> {
    let mut names: Vec<String> = tags
        .filter(|tag| {
            let named = tag.strip_prefix("c:").and_then(|rest| rest.split_once('/'));
            let kinds = [
                "ingots",
                "ores",
                "dusts",
                "gems",
                "nuggets",
                "storage_blocks",
                "dyes",
            ];
            named.is_some_and(|(kind, _)| kinds.contains(&kind))
                || matches!(tag.as_str(), "minecraft:planks" | "minecraft:logs")
        })
        .collect();
    names.sort();
    names.into_iter().next()
}

/// The slots of the block at `pos` that hold something, as items.
pub fn slots(game: &Game, pos: Pos) -> Vec<Option<Stack>> {
    let slots = game.item_slots(pos);
    slots
        .iter()
        .map(|slot| Some(stack_of(&game.stack(slot.as_ref()?))))
        .collect()
}

pub fn set_slot(game: &mut Game, pos: Pos, slot: u32, stack: Option<&Stack>) -> bool {
    let made = stack.map(|s| game.engine(&item_of(&s.item, s.count)));
    match made {
        Some(None) => false,
        made => game.set_item_slot(pos, slot, made.flatten()),
    }
}
