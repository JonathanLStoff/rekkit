//! What the blocks of a network do: its controller runs them all.

use super::craft;
use super::net::{Access, Net};
use super::stores::{put, read_cell, set_slot, slots, take, write_cell};
use super::{SIDES, id, set_property, side_at, stack_of};
use ae::item::{Item, Stack};
use ae::network::{Pos, beside};
use ae::storage::{Cell, Kinds, Store};
use rekkit_hooks::{Game, machine};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ops::Range;

/// The sides an interface looks at, in its order.
pub const INTERFACE_ORDER: [usize; 6] = [2, 3, 5, 4, 1, 0];
/// The interface's slots: what it keeps ready, then its patterns.
pub const STOCK: usize = 8;
pub const PATTERNS: Range<usize> = 8..17;
/// The IO port's slots: cells to work on, then those that are done.
const PORT_IN: Range<usize> = 0..6;
const PORT_OUT: Range<usize> = 6..12;
/// Items an IO port moves in a tick, and units for each kind it moves.
const PORT_ITEMS: i64 = 768;
const PORT_POWER: f32 = 5.0;
const EVERY: u32 = 5;
const EMITTER_EVERY: u32 = 20;
const KEY: &str = "device";

/// What a block is set to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Device {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ghosts: Vec<Option<Stack>>,
    /// 0 always, 1 without a signal, 2 with one, 3 once for each. An emitter: 1 gives a signal below its limit.
    pub redstone: u8,
    /// A bus: 0 one item, 1 a stack, 2 crafts what is lacking, 3 always crafts. An IO port: 0 empties cells, 1 fills.
    pub mode: u8,
    /// When the IO port lets go of a cell: 0 empty, 1 when done, 2 full.
    pub full: u8,
    pub priority: i32,
    pub limit: i64,
    pub locked: bool,
    /// What the storage monitor counts.
    pub shown: i64,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
}

impl Default for Device {
    fn default() -> Self {
        Self {
            ghosts: Vec::new(),
            redstone: 0,
            mode: 0,
            full: 0,
            priority: 1,
            limit: 1,
            locked: false,
            shown: 0,
            name: String::new(),
        }
    }
}

impl Device {
    pub fn filter(&self) -> Vec<Item> {
        self.ghosts
            .iter()
            .flatten()
            .map(|s| s.item.clone())
            .collect()
    }

    /// Whether it works with or without this signal.
    fn runs(&self, signal: bool) -> bool {
        match self.redstone {
            1 => !signal,
            2 => signal,
            3 => false,
            _ => true,
        }
    }
}

pub fn read(nbt: &mod_api::Compound) -> Device {
    machine::get(nbt, KEY).unwrap_or_default()
}

pub fn device(game: &mut Game, pos: Pos) -> Device {
    game.native_with_mod_block_entity(pos, |e| read(&e.nbt))
        .unwrap_or_default()
}

/// Changes what the block at `pos` is set to, and shows it to the players.
pub fn set(game: &mut Game, pos: Pos, change: impl FnOnce(&mut Device)) {
    game.native_with_mod_block_entity(pos, |e| {
        let mut device = read(&e.nbt);
        change(&mut device);
        machine::put(&mut e.nbt, KEY, &device);
    });
    game.sync(pos);
}

pub struct Bus {
    pub pos: Pos,
    pub side: usize,
    imports: bool,
    device: Device,
    /// The signal it had when last looked at.
    signal: bool,
}

/// Items asked for after the stores are closed.
enum Order {
    Make(Stack, Pos),
    Hand(Stack, Pos),
}

impl Net {
    pub fn look_at_buses(&mut self, game: &mut Game) {
        let old: HashMap<Pos, bool> = self.buses.drain(..).map(|b| (b.pos, b.signal)).collect();
        for (name, imports) in [("import_bus", true), ("export_bus", false)] {
            for pos in self.all(name) {
                let Some(side) = side_at(game, pos) else {
                    continue;
                };
                self.buses.push(Bus {
                    pos,
                    side,
                    imports,
                    device: device(game, pos),
                    signal: old.get(&pos).copied().unwrap_or(false),
                });
            }
        }
    }

    pub fn run_devices(&mut self, game: &mut Game) {
        self.run_buses(game);
        for port in self.all("io_port") {
            self.run_port(game, port);
        }
        if self.ticks.is_multiple_of(EVERY) {
            for interface in self.all("interface") {
                self.stock(game, interface);
            }
            for chest in self.all("chest") {
                self.swallow(game, chest);
            }
            for monitor in self.all("storage_monitor") {
                self.count_for(game, monitor);
            }
        }
        if self.ticks.is_multiple_of(EMITTER_EVERY) {
            for emitter in self.all("level_emitter") {
                self.emit(game, emitter);
            }
        }
    }

    fn run_buses(&mut self, game: &mut Game) {
        let regular = self.ticks.is_multiple_of(EVERY);
        let mut due = Vec::new();
        for (i, bus) in self.buses.iter_mut().enumerate() {
            let pulses = bus.device.redstone == 3;
            if !regular && !pulses {
                continue;
            }
            let signal = bus.device.redstone != 0 && game.native_neighbor_signal(bus.pos) > 0;
            let rises = signal && !bus.signal;
            bus.signal = signal;
            if pulses && rises || regular && bus.device.runs(signal) {
                due.push(i);
            }
        }
        if due.is_empty() {
            return;
        }
        let buses = std::mem::take(&mut self.buses);
        let crafting = std::mem::take(&mut self.crafting);
        let patterns = std::mem::take(&mut self.patterns);
        let mut orders = Vec::new();
        // What the imports bring is told to the crafting after it is back.
        let mut came = Vec::new();
        self.storage(game, |access| {
            for bus in due.into_iter().map(|i| &buses[i]) {
                if bus.imports {
                    came.extend(import(access, bus));
                    continue;
                }
                let busy = |item: &Item| crafting.is_ordered(item, bus.pos);
                let makes = |item: &Item| {
                    let pattern = patterns.iter().find(|p| p.output.item == *item);
                    pattern.map(|p| p.output.count)
                };
                orders.extend(export(access, bus, &busy, &makes));
            }
        });
        self.buses = buses;
        self.crafting = crafting;
        self.patterns = patterns;
        for stack in &came {
            self.crafting.arrived(stack);
        }
        for order in orders {
            match order {
                Order::Make(stack, by) => self.crafting.order(&stack, Some(by)),
                Order::Hand(stack, to) => self.crafting.hand(&stack, to),
            }
        }
    }

    /// Keeps in an interface what it is set to, and asks for what is lacking (`requestUpdate`).
    fn stock(&mut self, game: &mut Game, pos: Pos) {
        let wanted = device(game, pos).ghosts;
        let held = slots(game, pos);
        let idle = (0..STOCK).all(|slot| {
            let wanted = wanted.get(slot).and_then(Option::as_ref);
            held.get(slot).and_then(Option::as_ref) == wanted
        });
        if idle {
            return;
        }
        for slot in 0..STOCK {
            let wanted = wanted.get(slot).and_then(Option::as_ref);
            let mut has = held.get(slot).cloned().flatten();
            if has.as_ref() == wanted {
                continue;
            }
            let before = has.clone();
            self.storage(game, |access| {
                let surplus = match (&has, wanted) {
                    (Some(has), Some(wanted)) if has.item == wanted.item => {
                        has.count - wanted.count
                    }
                    (Some(has), _) => has.count,
                    (None, _) => 0,
                };
                if let Some(stack) = has.as_mut().filter(|_| surplus > 0)
                    && access.power.take(surplus as f32)
                {
                    stack.count -= access.add(&stack.item, surplus);
                }
                has = has.take().filter(|stack| stack.count > 0);
                let Some(wanted) = wanted else { return };
                let there = match &has {
                    Some(has) if has.item != wanted.item => return,
                    Some(has) => has.count,
                    None => 0,
                };
                let lacking = wanted.count.min(access.world.max_stack(&wanted.item)) - there;
                if lacking > 0 && access.power.take(lacking as f32) {
                    let got = access.extract(&wanted.item, lacking);
                    has = Some(wanted.item.many(there + got)).filter(|s| s.count > 0);
                }
            });
            if has != before {
                set_slot(game, pos, slot as u32, has.as_ref());
            }
            if let Some(wanted) = wanted
                && has.is_none_or(|has| has.item == wanted.item && has.count < wanted.count)
                && !self.crafting.is_ordered(&wanted.item, pos)
                && self.patterns.iter().any(|p| p.output.item == wanted.item)
            {
                self.crafting.order(&wanted.item.many(1), Some(pos));
            }
        }
    }

    /// Items piped into a chest go into the network.
    fn swallow(&mut self, game: &mut Game, pos: Pos) {
        let Some(mut stack) = slots(game, pos).into_iter().nth(1).flatten() else {
            return;
        };
        let went = self.storage(game, |access| access.add(&stack.item, stack.count));
        if went > 0 {
            stack.count -= went;
            set_slot(game, pos, 1, Some(&stack).filter(|s| s.count > 0));
        }
    }

    fn count_for(&mut self, game: &mut Game, pos: Pos) {
        let now = device(game, pos);
        let Some(item) = now.filter().into_iter().next() else {
            return;
        };
        let count = self.storage(game, |access| access.count(&item));
        if count != now.shown {
            set(game, pos, |d| d.shown = count);
        }
    }

    fn emit(&mut self, game: &mut Game, pos: Pos) {
        let device = device(game, pos);
        let filter = device.filter().into_iter().next();
        let stored: i64 = self.storage(game, |access| {
            let listed = access.list();
            let same = |s: &&Stack| {
                let filter = filter.as_ref();
                filter.is_none_or(|f| access.world.same_type(f, &s.item))
            };
            listed.iter().filter(same).map(|s| s.count).sum()
        });
        let reached = stored >= device.limit;
        signal(game, pos, reached != (device.redstone == 1));
    }

    fn run_port(&mut self, game: &mut Game, pos: Pos) {
        let held = game.item_slots(pos);
        let next = held
            .iter()
            .take(PORT_IN.end)
            .enumerate()
            .find_map(|(i, s)| {
                let stack = s.as_ref()?;
                let cell = read_cell(&game.item_id(stack.item()), stack)?;
                Some((i, stack.clone(), cell))
            });
        let Some((slot, stack, mut cell)) = next else {
            return;
        };
        let device = device(game, pos);
        if !device.runs(game.native_neighbor_signal(pos) > 0) {
            return;
        }
        let fills = device.mode == 1;
        let moved = self.storage(game, |access| {
            if fills {
                fill(access, &mut cell)
            } else {
                empty(access, &mut cell)
            }
        });
        let stack = if cell.changed {
            write_cell(&cell, &stack).unwrap_or(stack)
        } else {
            stack
        };
        let state = if cell.used() >= cell.bytes {
            2
        } else {
            u8::from(cell.used() > 0)
        };
        let done = !moved
            && (state == device.full || device.full == 1 && state == if fills { 2 } else { 0 });
        let free = held.iter().take(PORT_OUT.end).skip(PORT_OUT.start);
        let free = free.enumerate().find(|(_, s)| s.is_none());
        if let Some((out, _)) = free.filter(|_| done)
            && self.power.take(1.0)
        {
            game.set_item_slot(pos, slot as u32, None);
            game.set_item_slot(pos, (PORT_OUT.start + out) as u32, Some(stack));
        } else if cell.changed {
            game.set_item_slot(pos, slot as u32, Some(stack));
        }
    }
}

/// Turns the emitter's signal on or off.
pub fn signal(game: &mut Game, pos: Pos, on: bool) {
    let before = game.native_block_property(pos, "lit");
    set_property(game, pos, "lit", &on.to_string());
    if before.as_deref() != Some(if on { "true" } else { "false" }) {
        game.native_update_signal_neighbors(pos);
        if let Some(side) = side_at(game, pos) {
            game.native_update_signal_neighbors(beside(pos, side));
        }
    }
}

/// Items from the network into the cell, up to what a tick moves; false when nothing went.
fn fill(access: &mut Access<'_, '_, '_>, cell: &mut Cell) -> bool {
    let mut left = PORT_ITEMS;
    let mut moved = false;
    let listed = if cell.filter.is_empty() {
        access.list()
    } else {
        let all = access.list();
        let wanted = |s: &Stack| {
            cell.filter
                .iter()
                .any(|f| access.world.same_type(f, &s.item))
        };
        all.into_iter().filter(wanted).collect()
    };
    for stack in listed {
        let fits = cell.room(&mut access.world, &stack.item, stack.count.min(left));
        if fits <= 0 {
            continue;
        }
        if !access.power.take(PORT_POWER) {
            return true;
        }
        let mut todo = fits;
        while todo > 0 {
            let got = access.extract(&stack.item, todo);
            if got == 0 {
                break;
            }
            cell.insert(&mut access.world, &stack.item, got);
            todo -= got;
            left -= got;
            moved = true;
        }
    }
    moved
}

fn empty(access: &mut Access<'_, '_, '_>, cell: &mut Cell) -> bool {
    let mut left = PORT_ITEMS;
    let mut moved = false;
    for stack in cell.stacks.clone() {
        let fits = access.room(&stack.item, stack.count.min(left));
        if fits <= 0 {
            continue;
        }
        if !access.power.take(PORT_POWER) {
            return true;
        }
        let went = access.insert(&stack.item, fits);
        cell.extract(&mut access.world, &stack.item, went);
        left -= went;
        moved |= went > 0;
    }
    moved
}

/// One move out of the container an import bus faces; gives what came.
fn import(access: &mut Access<'_, '_, '_>, bus: &Bus) -> Option<Stack> {
    let (at, side) = (beside(bus.pos, bus.side), SIDES[bus.side ^ 1]);
    let held = access.world.0.native_container_slots(at, side)?;
    let held: Vec<Stack> = held
        .iter()
        .filter_map(|v| v.stack.as_ref().map(stack_of))
        .collect();
    let filter = bus.device.filter();
    let passes: Vec<Option<&Item>> = if filter.is_empty() {
        vec![None]
    } else {
        filter.iter().map(Some).collect()
    };
    for wanted in passes {
        let fits = |s: &&Stack| wanted.is_none_or(|w| access.world.same_type(w, &s.item));
        let Some(first) = held.iter().find(fits).map(|s| s.item.clone()) else {
            continue;
        };
        let there: i64 = held
            .iter()
            .filter(|s| s.item == first)
            .map(|s| s.count)
            .sum();
        let most = if bus.device.mode == 1 { 64 } else { 1 };
        let amount = access.room(&first, there.min(most));
        if amount > 0 && access.power.has(amount as f32) {
            let taken = take(access.world.0, at, side, &first, amount);
            access.power.take(taken as f32);
            let went = access.insert(&first, taken);
            if went < taken {
                put(access.world.0, at, side, &first, taken - went, true);
            }
            return Some(first.many(went)).filter(|s| s.count > 0);
        }
    }
    None
}

/// One move into the container an export bus faces, and what it has crafted.
fn export(
    access: &mut Access<'_, '_, '_>,
    bus: &Bus,
    busy: &dyn Fn(&Item) -> bool,
    makes: &dyn Fn(&Item) -> Option<i64>,
) -> Vec<Order> {
    let (at, side) = (beside(bus.pos, bus.side), SIDES[bus.side ^ 1]);
    let mut orders = Vec::new();
    for item in bus.device.filter() {
        let most = if bus.device.mode == 1 {
            access.world.max_stack(&item)
        } else {
            1
        };
        let fits = put(access.world.0, at, side, &item, most, false);
        if fits == 0 || busy(&item) {
            continue;
        }
        match bus.device.mode {
            3 => {
                if let Some(count) = makes(&item) {
                    orders.push(Order::Make(item.many(count), bus.pos));
                    orders.push(Order::Hand(item.many(count), bus.pos));
                }
            }
            2 => orders.push(Order::Hand(item.many(fits), bus.pos)),
            _ => {
                let got = access.extract(&item, fits);
                let paid = access.power.pay_for(got);
                let went = put(access.world.0, at, side, &item, paid, true);
                access.insert(&item, got - went);
                if went > 0 {
                    return orders;
                }
            }
        }
    }
    orders
}

/// Whether slot `slot` of the block `name` takes this item, by its name in the mod.
pub fn takes(name: &str, slot: usize, item: Option<&str>) -> bool {
    let is_cell = item.is_some_and(|i| ae::storage::cell_bytes(i).is_some());
    match name {
        "drive" | "preformatter" => is_cell,
        "io_port" => is_cell && PORT_IN.contains(&slot),
        "chest" => slot == 1 || is_cell,
        "pattern_provider" => item == Some(craft::ENCODED),
        "interface" => !PATTERNS.contains(&slot) || item == Some(craft::ENCODED),
        "wireless_access_point" => item == Some("wireless_booster"),
        "controller" => slot == 0 && item == Some("wireless_access_terminal"),
        "pattern_encoder" => item == Some("blank_pattern") || item == Some(craft::ENCODED),
        "quartz_grindstone" => slot < 3,
        "crafting_terminal" => true,
        _ => false,
    }
}

/// The full name of one of our items.
pub fn own(name: &str) -> Item {
    Item::plain(&id(name))
}
