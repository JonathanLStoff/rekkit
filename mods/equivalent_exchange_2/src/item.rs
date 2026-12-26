//! A stack as the devices see it, and what they all do with their slots.

use std::ops::Range;

use rekkit_core::inventory::ItemStack;

use crate::emc;
use crate::klein::Star;

/// The engine glue fills `max_damage` and `points` in, and writes `points` back to the star.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub stack: ItemStack,
    pub max_damage: u32,
    pub points: i32,
}

/// A device's slots.
pub type Slots = [Option<Item>];

impl Item {
    pub fn new(id: &str, count: u32) -> Self {
        Self {
            stack: ItemStack::new(id.to_string(), count),
            max_damage: 0,
            points: 0,
        }
    }

    pub fn id(&self) -> &str {
        &self.stack.item_id
    }

    pub fn star(&self) -> Option<Star> {
        Star::from_id(self.id())
    }

    /// The EMC of one of the stack.
    pub fn emc(&self) -> i32 {
        emc::of(self.id(), u32::from(self.stack.damage), self.max_damage)
    }

    /// Whether the two merge, their counts aside.
    pub fn same(&self, other: &Item) -> bool {
        self.id() == other.id()
            && self.stack.damage == other.stack.damage
            && self.stack.extra == other.stack.extra
            && self.points == other.points
    }

    pub fn room(&self) -> u32 {
        self.stack.max_stack_size.saturating_sub(self.stack.count)
    }

    pub fn with_count(&self, count: u32) -> Self {
        let mut one = self.clone();
        one.stack.count = count;
        one
    }

    /// `addKleinStarPoints`: all or nothing.
    pub fn charge(&mut self, points: i32) -> bool {
        let new = self.star().and_then(|star| star.add(self.points, points));
        self.points = new.unwrap_or(self.points);
        new.is_some()
    }

    /// `takeKleinStarPoints`: all or nothing.
    pub fn drain(&mut self, points: i32) -> bool {
        let new = self.star().and_then(|star| star.take(self.points, points));
        self.points = new.unwrap_or(self.points);
        new.is_some()
    }
}

/// Takes one item out of a slot.
pub fn take_one(slot: &mut Option<Item>) -> Option<Item> {
    let item = slot.as_mut()?;
    let one = item.with_count(1);
    item.stack.count = item.stack.count.saturating_sub(1);
    if item.stack.count == 0 {
        *slot = None;
    }
    Some(one)
}

/// Puts the stack into the first slots of `range` that merge with it or are empty; returns what is left.
pub fn insert(slots: &mut Slots, range: Range<usize>, mut item: Item) -> Option<Item> {
    for slot in slots.get_mut(range).unwrap_or_default() {
        let Some(there) = slot else {
            *slot = Some(item);
            return None;
        };
        if there.same(&item) {
            let moved = there.room().min(item.stack.count);
            there.stack.count += moved;
            item.stack.count -= moved;
            if item.stack.count == 0 {
                return None;
            }
        }
    }
    Some(item)
}
