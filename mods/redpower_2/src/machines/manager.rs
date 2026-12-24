//! The manager (`TileManager`): keeps the inventory in front of it stocked as its 24 template
//! slots say. It sends the excess into the tube behind, takes what comes by, and asks managers
//! of a lower priority on the same network for what is short.

use crate::core::machine_lib::{FilterMap, ItemCatalog, SlotRange, Slots};
use crate::machine::base::MachineFlags;
use crate::machine::breaker::TubeBuffer;
use crate::machines::sorter::color_to_tag;
use crate::ItemStack;
use std::collections::HashMap;

/// Template slots.
pub const MANAGER_SLOTS: usize = 24;
/// It rests below this voltage.
pub const MANAGER_MIN_VOLTAGE: f64 = 60.0;
/// Power for each item it moves.
pub const MANAGER_POWER_PER_ITEM: u32 = 25;
/// Power for each request it makes.
pub const MANAGER_POWER_PER_REQUEST: f64 = 100.0;

/// `TileManager`.
#[derive(Debug, Clone, PartialEq)]
pub struct TileManager {
    pub contents: [Option<ItemStack>; MANAGER_SLOTS],
    /// 0 keeps the template's counts; 1 takes any amount of the template's items.
    pub mode: u8,
    /// 0 for any colour, else 1..=16.
    pub color: u8,
    pub priority: u32,
    pub flags: MachineFlags,
    pub buffer: TubeBuffer,
    pub scheduled_tick: Option<u32>,
    pub voltage: f64,
    pub power_drawn: f64,
    /// The template slot requests start from, so that one it cannot get does not hold up the rest.
    pub turn: usize,
}

impl Default for TileManager {
    fn default() -> Self {
        Self {
            contents: [const { None }; MANAGER_SLOTS],
            mode: 0,
            color: 0,
            priority: 0,
            flags: MachineFlags::NONE,
            buffer: TubeBuffer::default(),
            scheduled_tick: None,
            voltage: 0.0,
            power_drawn: 0.0,
            turn: 0,
        }
    }
}

impl TileManager {
    /// A manager from its slots and saved state.
    pub fn load(items: &Slots, nbt: &HashMap<String, String>, voltage: f64) -> Self {
        let number = |key: &str| nbt.get(key).and_then(|v| v.parse::<u32>().ok());
        let buffer = nbt.get("buffer").and_then(|v| serde_json::from_str(v).ok());
        Self {
            contents: std::array::from_fn(|i| items.get(i).cloned().flatten()),
            mode: number("mode").unwrap_or(0) as u8,
            color: number("color").unwrap_or(0) as u8,
            priority: number("priority").unwrap_or(0),
            flags: MachineFlags::from_bits(number("flags").unwrap_or(0) as u8),
            buffer: buffer.unwrap_or_default(),
            scheduled_tick: number("sched"),
            voltage,
            power_drawn: 0.0,
            turn: number("turn").unwrap_or(0) as usize % MANAGER_SLOTS,
        }
    }

    /// Saves what a tick changes; its settings are the screen's.
    pub fn save(&self, nbt: &mut HashMap<String, String>) {
        nbt.insert("flags".into(), self.flags.to_bits().to_string());
        nbt.insert("turn".into(), self.turn.to_string());
        let sched = self.scheduled_tick.map(|t| t.to_string());
        let buffer = (!self.buffer.is_empty())
            .then(|| serde_json::to_string(&self.buffer).ok())
            .flatten();
        for (key, value) in [("sched", sched), ("buffer", buffer)] {
            match value {
                Some(v) => nbt.insert(key.into(), v),
                None => nbt.remove(key),
            };
        }
    }

    fn charged(&self) -> bool {
        self.voltage >= MANAGER_MIN_VOLTAGE
    }

    /// What `inv` is short of, by template slot.
    fn short(&self, inv: &Slots, cat: &dyn ItemCatalog) -> Vec<u32> {
        let map = FilterMap::new(&self.contents, cat);
        let mut counts = map.gen_match_counts();
        map.dec_match_counts(&mut counts, inv, SlotRange::all(inv.len()));
        counts
    }

    /// How many of `item`, coming by in a tube with `color`, go into `inv` (`handleTubeItem`).
    /// Only items another manager sent carry a priority, and those go straight to it.
    pub fn takes(&self, item: &ItemStack, color: u8, inv: &Slots, cat: &dyn ItemCatalog) -> u32 {
        if !self.charged() || color != self.color && self.color != 0 && color != 0 {
            return 0;
        }
        let map = FilterMap::new(&self.contents, cat);
        if self.mode == 1 {
            return if map.contains_key(item) {
                item.count
            } else {
                0
            };
        }
        map.dec_match_count(&mut self.short(inv, cat), item)
    }

    /// The slot of `inv` this manager gives up for `wanted`, asked for by a manager of `color`
    /// and `priority` (`requestTubeItem`).
    pub fn supplies(
        &self,
        wanted: &ItemStack,
        color: u8,
        priority: u32,
        inv: &Slots,
        cat: &dyn ItemCatalog,
    ) -> Option<usize> {
        let map = FilterMap::new(&self.contents, cat);
        if self.flags.active
            || !self.charged()
            || !map.contains_key(wanted)
            || priority <= self.priority
            || color != self.color && self.color > 0
        {
            return None;
        }
        inv.iter().position(|s| {
            s.as_ref().is_some_and(|s| {
                s.count > 0 && s.item_id == wanted.item_id && s.damage == wanted.damage
            })
        })
    }

    /// `scanInventory`: moves one excess stack out of `inv` into the buffer, or returns what to
    /// ask the network for, at most two stacks a time.
    pub fn scan(&mut self, inv: Option<&mut Slots>, cat: &dyn ItemCatalog) -> Vec<ItemStack> {
        let Some(inv) = inv.filter(|_| self.charged()) else {
            return Vec::new();
        };
        let map = FilterMap::new(&self.contents, cat);
        let mut counts = map.gen_match_counts();
        for slot in inv.iter_mut() {
            let Some(item) = slot.as_mut().filter(|s| s.count > 0) else {
                continue;
            };
            let keep = match self.mode {
                0 => map.dec_match_count(&mut counts, item),
                _ if map.contains_key(item) => item.count,
                _ => 0,
            };
            if keep >= item.count {
                continue;
            }
            let mut excess = item.clone();
            excess.count -= keep;
            item.count = keep;
            if keep == 0 {
                *slot = None;
            }
            self.power_drawn += f64::from(MANAGER_POWER_PER_ITEM * excess.count);
            self.buffer.add_new_color(excess, color_to_tag(self.color));
            self.flags.active = true;
            self.scheduled_tick = Some(5);
            return Vec::new();
        }
        let mut requests = Vec::new();
        let mut stocked = false;
        if self.mode == 0 && map.size() > 0 {
            let short = self.short(inv, cat);
            stocked = short.iter().all(|&n| n == 0);
            self.turn = (self.turn + 1) % MANAGER_SLOTS;
            let first = |range: std::ops::Range<usize>| range.into_iter().find(|&n| short[n] != 0);
            for n in [first(self.turn..MANAGER_SLOTS), first(0..self.turn)]
                .into_iter()
                .flatten()
            {
                if let Some(mut want) = self.contents[n].clone() {
                    want.count = short[n].min(64);
                    requests.push(want);
                }
            }
        }
        // It signals while everything it keeps is there.
        self.flags.powered = stocked;
        requests
    }

    /// One game tick; true when `scan` is due.
    pub fn tick(&mut self, drain: &mut dyn FnMut(&mut TubeBuffer)) -> bool {
        match self.scheduled_tick {
            Some(t) if t <= 1 => self.scheduled_tick = None,
            Some(t) => {
                self.scheduled_tick = Some(t - 1);
                return false;
            }
            None => {
                self.scheduled_tick = Some(10);
                return false;
            }
        }
        if !self.flags.active {
            return self.charged();
        }
        if self.buffer.is_empty() {
            self.flags.active = false;
        } else {
            drain(&mut self.buffer);
            self.scheduled_tick = Some(if self.buffer.is_empty() { 5 } else { 10 });
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::machine_lib::PlainCatalog;

    fn item(id: &str, n: u32) -> Option<ItemStack> {
        Some(ItemStack::new(id, n))
    }

    fn manager(template: &[Option<ItemStack>]) -> TileManager {
        TileManager::load(template, &HashMap::new(), 100.0)
    }

    #[test]
    fn sends_the_excess_in_its_colour() {
        let mut m = manager(&[item("minecraft:sand", 10)]);
        m.color = 3;
        let mut inv = [item("minecraft:sand", 8), item("minecraft:sand", 8)];
        assert!(m.scan(Some(&mut inv), &PlainCatalog).is_empty());
        assert_eq!(inv[1], item("minecraft:sand", 2));
        let sent = m.buffer.last().expect("the excess");
        assert_eq!((sent.item.count, sent.color), (6, color_to_tag(3)));
        assert_eq!(m.power_drawn, 150.0);
        let reloaded = {
            let mut nbt = HashMap::new();
            m.save(&mut nbt);
            TileManager::load(&m.contents, &nbt, 100.0)
        };
        assert_eq!(reloaded.buffer, m.buffer);
    }

    #[test]
    fn asks_for_what_is_short_and_signals_when_stocked() {
        let mut m = manager(&[item("minecraft:sand", 10)]);
        let mut inv = [item("minecraft:sand", 4), None];
        let asked = m.scan(Some(&mut inv), &PlainCatalog);
        assert_eq!(asked, [ItemStack::new("minecraft:sand", 6)]);
        assert!(!m.flags.powered);
        inv[1] = item("minecraft:sand", 6);
        assert!(m.scan(Some(&mut inv), &PlainCatalog).is_empty());
        assert!(m.flags.powered);
    }

    #[test]
    fn any_amount_mode_only_turns_away_strangers() {
        let mut m = manager(&[item("minecraft:sand", 1)]);
        m.mode = 1;
        let mut inv = [item("minecraft:sand", 64), item("minecraft:dirt", 5)];
        m.scan(Some(&mut inv), &PlainCatalog);
        assert_eq!(inv, [item("minecraft:sand", 64), None]);
        let sand = ItemStack::new("minecraft:sand", 40);
        assert_eq!(m.takes(&sand, 0, &inv, &PlainCatalog), 40);
        let dirt = ItemStack::new("minecraft:dirt", 1);
        assert_eq!(m.takes(&dirt, 0, &inv, &PlainCatalog), 0);
    }

    #[test]
    fn colour_and_priority_decide_who_supplies() {
        let mut m = manager(&[item("minecraft:sand", 10)]);
        let (inv, cat) = ([None, item("minecraft:sand", 9)], PlainCatalog);
        let sand = ItemStack::new("minecraft:sand", 64);
        assert_eq!(m.takes(&sand, 5, &inv, &cat), 1);
        assert_eq!(m.supplies(&sand, 5, 0, &inv, &cat), None, "same priority");
        assert_eq!(m.supplies(&sand, 5, 1, &inv, &cat), Some(1));
        m.color = 2;
        assert_eq!(m.takes(&sand, 5, &inv, &cat), 0);
        assert_eq!(m.takes(&sand, 0, &inv, &cat), 1, "unpainted items pass");
        assert_eq!(m.supplies(&sand, 5, 1, &inv, &cat), None);
        m.color = 5;
        m.voltage = 59.0;
        assert_eq!(m.supplies(&sand, 5, 1, &inv, &cat), None);
        assert_eq!(m.takes(&sand, 5, &inv, &cat), 0);
    }
}
