//! What a network stores: cells, and all of its stores as one (`CellInventory`, `CellInventoryHandler`,
//! `MEInventoryArray`). `W` is what a store needs to reach its items; a cell needs nothing.

use crate::item::{Item, Stack};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;

/// Kinds of items one cell holds.
pub const TYPES: i64 = 63;
/// Items in a byte.
const PER_BYTE: i64 = 8;

/// What the game knows of items.
pub trait Kinds {
    /// The same for a filter: any damage of a tool, any ingot of the same metal.
    fn same_type(&self, a: &Item, b: &Item) -> bool;
    fn max_stack(&self, item: &Item) -> i64;
    /// Not a cell with something in it.
    fn storable(&self, item: &Item) -> bool;
}

/// A place that stores items for the network.
pub trait Store<W: Kinds> {
    fn priority(&self) -> i32 {
        0
    }
    /// It only takes these, if any.
    fn filter(&self) -> &[Item] {
        &[]
    }
    fn count(&self, world: &mut W, item: &Item) -> i64;
    fn list(&self, world: &mut W, into: &mut Vec<Stack>);
    /// How many of these fit, up to `count`.
    fn room(&self, world: &mut W, item: &Item, count: i64) -> i64;
    /// Stores as many as fit, and says how many.
    fn insert(&mut self, world: &mut W, item: &Item, count: i64) -> i64;
    /// Takes up to `count`, and says how many.
    fn extract(&mut self, world: &mut W, item: &Item, count: i64) -> i64;
}

impl<W: Kinds, S: Store<W>> Store<W> for &mut S {
    fn priority(&self) -> i32 {
        (**self).priority()
    }
    fn filter(&self) -> &[Item] {
        (**self).filter()
    }
    fn count(&self, world: &mut W, item: &Item) -> i64 {
        (**self).count(world, item)
    }
    fn list(&self, world: &mut W, into: &mut Vec<Stack>) {
        (**self).list(world, into);
    }
    fn room(&self, world: &mut W, item: &Item, count: i64) -> i64 {
        (**self).room(world, item, count)
    }
    fn insert(&mut self, world: &mut W, item: &Item, count: i64) -> i64 {
        (**self).insert(world, item, count)
    }
    fn extract(&mut self, world: &mut W, item: &Item, count: i64) -> i64 {
        (**self).extract(world, item, count)
    }
}

/// Bytes of a cell, by the name of its item.
pub fn cell_bytes(name: &str) -> Option<i64> {
    Some(match name {
        "storage_cell_1k" => 1024,
        "storage_cell_4k" => 4096,
        "storage_cell_16k" => 16384,
        "storage_cell_64k" => 65536,
        _ => return None,
    })
}

/// What a cell with so many bytes costs a drive or chest each tick.
pub fn cell_power(bytes: i64) -> f32 {
    match bytes {
        1024 => 0.5,
        4096 => 1.0,
        16384 => 1.5,
        65536 => 2.0,
        _ => 0.0,
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cell {
    #[serde(skip)]
    pub bytes: i64,
    #[serde(skip)]
    pub priority: i32,
    #[serde(rename = "i", skip_serializing_if = "Vec::is_empty")]
    pub stacks: Vec<Stack>,
    #[serde(rename = "f", skip_serializing_if = "Vec::is_empty")]
    pub filter: Vec<Item>,
    #[serde(rename = "n", skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// It holds something else than what its item says.
    #[serde(skip)]
    pub changed: bool,
}

impl Cell {
    pub fn is_blank(&self) -> bool {
        self.stacks.is_empty() && self.filter.is_empty() && self.name.is_empty()
    }

    pub fn items(&self) -> i64 {
        self.stacks.iter().map(|s| s.count).sum()
    }

    fn bytes_per_type(&self) -> i64 {
        self.bytes / 128
    }

    pub fn used(&self) -> i64 {
        let types = self.stacks.len() as i64;
        types * self.bytes_per_type() + (self.items() + PER_BYTE - 1) / PER_BYTE
    }

    /// Items that still fit, of the kinds it has.
    fn left(&self) -> i64 {
        let started = (PER_BYTE - self.items() % PER_BYTE) % PER_BYTE;
        ((self.bytes - self.used()) * PER_BYTE + started).max(0)
    }

    fn fits_new_type(&self) -> bool {
        let (free, each) = (self.bytes - self.used(), self.bytes_per_type());
        let started = self.items() % PER_BYTE != 0;
        let types = (TYPES - self.stacks.len() as i64).min(free / each.max(1));
        (free > each || free == each && started) && types > 0
    }

    fn accepts(&self, kinds: &impl Kinds, item: &Item) -> bool {
        let filter = &self.filter;
        kinds.storable(item)
            && (filter.is_empty() || filter.iter().any(|f| kinds.same_type(f, item)))
    }

    fn find(&self, item: &Item) -> Option<usize> {
        self.stacks.iter().position(|s| s.item == *item)
    }
}

impl<W: Kinds> Store<W> for Cell {
    fn priority(&self) -> i32 {
        self.priority
    }

    fn filter(&self) -> &[Item] {
        &self.filter
    }

    fn count(&self, _: &mut W, item: &Item) -> i64 {
        self.find(item).map_or(0, |i| self.stacks[i].count)
    }

    fn list(&self, _: &mut W, into: &mut Vec<Stack>) {
        into.extend(self.stacks.iter().cloned());
    }

    fn room(&self, world: &mut W, item: &Item, count: i64) -> i64 {
        if !self.accepts(world, item) {
            return 0;
        }
        let left = if self.find(item).is_some() {
            self.left()
        } else if self.fits_new_type() {
            self.left() - PER_BYTE * self.bytes_per_type()
        } else {
            0
        };
        left.clamp(0, count.max(0))
    }

    fn insert(&mut self, world: &mut W, item: &Item, count: i64) -> i64 {
        let stored = self.room(world, item, count);
        if stored > 0 {
            match self.find(item) {
                Some(i) => self.stacks[i].count += stored,
                None => self.stacks.push(item.many(stored)),
            }
            self.changed = true;
        }
        stored
    }

    fn extract(&mut self, _: &mut W, item: &Item, count: i64) -> i64 {
        let Some(i) = self.find(item) else { return 0 };
        let taken = count.clamp(0, self.stacks[i].count);
        self.stacks[i].count -= taken;
        if self.stacks[i].count == 0 {
            self.stacks.remove(i);
        }
        self.changed |= taken > 0;
        taken
    }
}

/// All stores of a network, the highest priority first.
pub struct Stores<'a, W: Kinds>(Vec<Box<dyn Store<W> + 'a>>);

impl<'a, W: Kinds> Stores<'a, W> {
    pub fn new(mut stores: Vec<Box<dyn Store<W> + 'a>>) -> Self {
        stores.sort_by_key(|s| Reverse(s.priority()));
        Self(stores)
    }

    pub fn count(&self, world: &mut W, item: &Item) -> i64 {
        self.0.iter().map(|s| s.count(world, item)).sum()
    }

    /// Each kind once, by name.
    pub fn list(&self, world: &mut W) -> Vec<Stack> {
        let mut all = Vec::new();
        for store in &self.0 {
            store.list(world, &mut all);
        }
        all.sort_by(|a, b| a.item.cmp(&b.item));
        all.dedup_by(|next, kept| {
            let same = next.item == kept.item;
            if same {
                kept.count += next.count;
            }
            same
        });
        all
    }

    pub fn room(&self, world: &mut W, item: &Item, count: i64) -> i64 {
        let mut left = count;
        for store in &self.0 {
            left -= store.room(world, item, left);
        }
        count - left
    }

    /// Stores as many as fit: first where the item already lies, then where it is asked for, then anywhere.
    pub fn insert(&mut self, world: &mut W, item: &Item, count: i64) -> i64 {
        let mut left = count;
        for pass in 0..3 {
            for store in &mut self.0 {
                let here = match pass {
                    0 => store.count(world, item) > 0,
                    1 => store.filter().iter().any(|f| world.same_type(f, item)),
                    _ => true,
                };
                if here && left > 0 {
                    left -= store.insert(world, item, left);
                }
            }
        }
        count - left
    }

    /// Takes up to `count`, at most one stack, from the lowest priority up.
    pub fn extract(&mut self, world: &mut W, item: &Item, count: i64) -> i64 {
        let wanted = count.min(world.max_stack(item));
        let mut left = wanted;
        for store in self.0.iter_mut().rev() {
            if left > 0 {
                left -= store.extract(world, item, left);
            }
        }
        wanted - left
    }
}
