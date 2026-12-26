//! Railcraft's loaders, unloaders and cart dispensers without the engine. Each `tick` moves items, liquid
//! or energy by the rules and returns what the engine must do through `Out`. The engine finds the cart
//! and the neighbouring inventories and tanks, and passes them in as plain values or traits.

use serde::{Deserialize, Serialize};

use crate::factory::{fits, put, put_any, shrink, Pile, Slot};

/// Phantom item filters of an item loader or unloader.
pub const FILTER_SLOTS: usize = 9;
/// Phantom minecart filters of an item or liquid loader or unloader.
pub const CART_FILTER_SLOTS: usize = 2;
/// Buffer of the item loader and unloader (`PhantomInventory`-free plain slots).
pub const BUFFER_SLOTS: usize = 9;
/// Cart dispenser inventory.
pub const DISPENSER_SLOTS: usize = 3;
/// Train dispenser pattern (phantom) and buffer.
pub const PATTERN_SLOTS: usize = 9;
pub const TRAIN_BUFFER_SLOTS: usize = 18;
/// Liquid loader and unloader: the two container slots (input 0, output 1).
pub const LIQUID_SLOTS: usize = 2;
/// Liquid tank of the loader and unloader, mB (`TileLiquidLoader` tank).
pub const LIQUID_TANK: f32 = 8000.0;
/// mB per tick a liquid loader pulls from each neighbouring tank (`TRANSFER_RATE`).
pub const LIQUID_PULL: f32 = 20.0;
/// mB per tick a liquid unloader pushes to each neighbouring tank (`TRANSFER_RATE`).
pub const LIQUID_PUSH: f32 = 80.0;
/// mB per tick moved between a tank and a tank cart (`minecartTankFillRate`).
pub const CART_FILL_RATE: f32 = 25.0;
/// Arm speed of the liquid loader, per tick (`PIPE_INCREMENT`), and its length range 0.0 to 1.0.
pub const PIPE_STEP: f32 = 0.01;
/// Liquid machines move containers every this many ticks (`processContainers`).
pub const PROCESS_EVERY: u64 = 8;
/// Train dispenser spawns one cart every this many ticks.
pub const DISPENSER_EVERY: u64 = 4;
/// Speed under which a cart counts as stopped.
pub const SLOW: f32 = 0.02;
/// Cart search distance: the inner cube left after shrinking the adjacent block by this (`0.1F`).
pub const ITEM_REACH: f32 = 0.1;
/// The liquid loader's search: `0.2F`.
pub const LIQUID_REACH: f32 = 0.2;
/// Energy a loader or unloader moves at most per packet: `512` without a transformer, `2048` with one.
pub const EU_PACKET: f32 = 512.0;
pub const EU_PACKET_TRANSFORMER: f32 = 2048.0;
/// Capacity: `ENERGY_BASE` plus `STORAGE_STEP` per storage upgrade and `LAPOTRON_STEP` per lapotron.
pub const ENERGY_BASE: f32 = 100_000.0;
pub const STORAGE_STEP: f32 = 10_000.0;
pub const LAPOTRON_STEP: f32 = 1_000_000.0;
/// Overclock factors: usage `1.5^n`, injection `1.3^n`.
pub const OVERCLOCK_USE: f32 = 1.5;
pub const OVERCLOCK_INJECT: f32 = 1.3;
pub const OVERCLOCK_CAP: u32 = 10;
pub const LAPOTRON_CAP: u32 = 9;
/// Energy upgrade slots of the energy loader and unloader: slots 2 to 5.
pub const ENERGY_UPGRADE_SLOTS: std::ops::Range<usize> = 2..6;

/// What the engine must do after a tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Out {
    /// The cart is let go (the redstone went on).
    pub release: bool,
    /// The redstone out changed to this value.
    pub powered: Option<bool>,
    /// Stacks to throw out into the world.
    pub eject: Vec<Pile>,
    /// A minecart item the dispenser places in front. The engine answers with `placed`.
    pub place: Option<Pile>,
    /// The placed cart links to the last cart of the train (`createLink`).
    pub link: bool,
    /// The dispenser took the cart in front: the engine removes that cart.
    pub pick_up: bool,
    /// The liquid loader's arm length after this tick.
    pub pipe: Option<f32>,
}

/// An inventory the rules move items between: a cart's slots, the machine's buffer or the neighbours.
pub trait Chests {
    fn count(&self, id: &str) -> u32;
    fn total(&self) -> u32;
    /// Every slot is at its stack size.
    fn full(&self) -> bool;
    /// One more of `one` fits.
    fn room(&self, one: &Pile) -> bool;
    /// The one item `take` would remove: `id`, or with `None` any id not in `not`.
    fn peek(&self, id: Option<&str>, not: &[String]) -> Option<Pile>;
    /// Removes one of `one` (same id and extra). False when there is none.
    fn take(&mut self, one: &Pile) -> bool;
    /// Adds one of `one` when `room` says so. False and nothing changes otherwise.
    fn put(&mut self, one: &Pile) -> bool;
}

/// A slice of slots as an inventory.
pub struct Inv<'a>(pub &'a mut [Slot]);

impl Chests for Inv<'_> {
    fn count(&self, id: &str) -> u32 {
        self.0
            .iter()
            .flatten()
            .filter(|p| p.id == id)
            .map(|p| p.count)
            .sum()
    }

    fn total(&self) -> u32 {
        self.0.iter().flatten().map(|p| p.count).sum()
    }

    fn full(&self) -> bool {
        self.0
            .iter()
            .all(|s| matches!(s, Some(p) if p.count >= p.most))
    }

    fn room(&self, one: &Pile) -> bool {
        self.0.iter().any(|s| fits(s, one))
    }

    fn peek(&self, id: Option<&str>, not: &[String]) -> Option<Pile> {
        self.0
            .iter()
            .flatten()
            .find(|p| match id {
                Some(want) => p.id == want,
                None => !not.contains(&p.id),
            })
            .map(|p| Pile {
                count: 1,
                ..p.clone()
            })
    }

    fn take(&mut self, one: &Pile) -> bool {
        match self
            .0
            .iter_mut()
            .find(|s| matches!(s, Some(p) if p.id == one.id && p.extra == one.extra))
        {
            Some(slot) => {
                shrink(slot, 1);
                true
            }
            None => false,
        }
    }

    fn put(&mut self, one: &Pile) -> bool {
        self.room(one) && put_any(self.0, one)
    }
}

/// The loader's own buffer, then the adjacent inventories. Items go to the adjacent ones first.
struct Both<'a> {
    own: Inv<'a>,
    adj: &'a mut dyn Chests,
}

impl Chests for Both<'_> {
    fn count(&self, id: &str) -> u32 {
        self.own.count(id) + self.adj.count(id)
    }

    fn total(&self) -> u32 {
        self.own.total() + self.adj.total()
    }

    fn full(&self) -> bool {
        self.own.full() && self.adj.full()
    }

    fn room(&self, one: &Pile) -> bool {
        self.own.room(one) || self.adj.room(one)
    }

    fn peek(&self, id: Option<&str>, not: &[String]) -> Option<Pile> {
        self.own.peek(id, not).or_else(|| self.adj.peek(id, not))
    }

    fn take(&mut self, one: &Pile) -> bool {
        self.own.take(one) || self.adj.take(one)
    }

    fn put(&mut self, one: &Pile) -> bool {
        self.adj.put(one) || self.own.put(one)
    }
}

/// What a cart offers the loaders. A cart with no slots (`k_()` 0) has no items to move.
pub trait Cart {
    /// The cart item's id, for the minecart filters.
    fn item(&self) -> &str;
    /// Speed under `SLOW`.
    fn slow(&self) -> bool;
    /// A powered cart (furnace cart): it counts as stopped.
    fn powered(&self) -> bool;
    /// The cart's inventory; empty when it has none.
    fn slots(&mut self) -> &mut [Slot];
    /// A tank cart's tank.
    fn tank(&mut self) -> Option<&mut FluidTank>;
    /// An energy cart's store.
    fn energy(&mut self) -> Option<&mut EnergyCart>;
}

/// A liquid tank as plain values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FluidTank {
    pub liquid: Option<String>,
    pub amount: f32,
    pub capacity: f32,
}

/// An energy cart's store (`IEnergyTransfer`): its energy, the tier of its loader, and the per-tick limit
/// (`getTransferLimit`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnergyCart {
    pub stored: f32,
    pub capacity: f32,
    pub tier: u32,
    pub limit: f32,
}

/// Container items: a liquid container's contents and its empty form (`LiquidManager.processContainers`).
pub trait Containers {
    fn is_container(&self, id: &str) -> bool;
    /// A full container: its liquid, amount and the empty container it leaves.
    fn emptied(&self, id: &str) -> Option<(String, f32, Pile)>;
    /// An empty container filled with `liquid`: the amount it takes and the full container.
    fn filled(&self, id: &str, liquid: &str) -> Option<(f32, Pile)>;
}

/// Liquid machines' ports: the tank, the two container slots, the neighbouring tanks (the loader's
/// sources, the unloader's targets) and the container rules.
pub struct FluidPorts<'a> {
    pub tank: &'a mut FluidTank,
    pub slots: &'a mut [Slot],
    pub others: &'a mut [FluidTank],
    pub containers: &'a dyn Containers,
}

/// Item loader and unloader filter mode (`EnumItemMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// Moves the filter's items to or from the cart, per the filter count.
    #[default]
    Transfer,
    /// Keeps the cart (or chests) at least at the filter count.
    Stock,
    /// Moves out what is above the filter count.
    Excess,
}

/// A phantom item filter: the item and the count the rules work to, and the item's stack size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    pub id: String,
    pub count: u32,
    pub most: u32,
}

/// The cart on a machine's side and the redstone that releases it. `set` changes the redstone out,
/// `arrive` notes a new cart (`setPowered(false)`, `cartSent`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Gate {
    /// The redstone out. On releases the cart.
    pub powered: bool,
    /// A BuildRust order that the next cart is a send cart (`sendCart`).
    pub send: bool,
    cart: Option<u128>,
    cart_send: bool,
}

impl Gate {
    /// Notes the cart on the side. True when it changed (new cart, or none now).
    fn arrive(&mut self, cart: Option<u128>, out: &mut Out) -> bool {
        if cart == self.cart {
            return false;
        }
        self.cart = cart;
        self.cart_send = cart.is_some() && std::mem::take(&mut self.send);
        self.set(false, out);
        true
    }

    fn set(&mut self, on: bool, out: &mut Out) {
        if self.powered != on {
            self.powered = on;
            out.powered = Some(on);
            out.release |= on;
        }
    }
}

/// Whether a cart's item is not one of the filters (when any filter is set).
fn mismatch(filters: &[Option<String>], item: &str) -> bool {
    filters.iter().any(Option::is_some) && !filters.iter().flatten().any(|f| f.as_str() == item)
}

/// Moves up to `rate` mB from `from` to `to` when `to` takes that liquid. Returns the amount moved.
fn move_fluid(from: &mut FluidTank, to: &mut FluidTank, rate: f32) -> f32 {
    let Some(liquid) = from.liquid.clone() else {
        return 0.0;
    };
    if to.liquid.as_deref().is_some_and(|l| l != liquid) {
        return 0.0;
    }
    let flow = rate.min(from.amount).min(to.capacity - to.amount).max(0.0);
    if flow <= 0.0 {
        return 0.0;
    }
    from.amount -= flow;
    if from.amount <= 0.0 {
        from.amount = 0.0;
        from.liquid = None;
    }
    to.liquid = Some(liquid);
    to.amount += flow;
    flow
}

/// Whether `into` takes more of `liquid` (`canPutLiquid`).
fn accepts(into: &FluidTank, liquid: Option<&str>) -> bool {
    into.amount < into.capacity && into.liquid.as_deref().is_none_or(|l| Some(l) == liquid)
}

/// Moves one container's worth in or out of the two slots, and ejects anything that is not a container.
fn spill(slots: &mut [Slot], containers: &dyn Containers, out: &mut Out) {
    for slot in slots.iter_mut().take(LIQUID_SLOTS) {
        if let Some(p) = slot.clone().filter(|p| !containers.is_container(&p.id)) {
            *slot = None;
            out.eject.push(p);
        }
    }
}

/// Item rules shared by the loader and the unloader.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemRules {
    pub mode: Mode,
    /// `cartShouldWait`: keep the cart until the mode's goal is met, not only until nothing moves.
    pub wait_till_complete: bool,
    pub filters: Vec<Option<Filter>>,
    pub cart_filters: Vec<Option<String>>,
    pub gate: Gate,
    /// Items moved for each filter id with this cart.
    moved: Vec<(String, u32)>,
}

impl ItemRules {
    /// One tick with `cart` on the side. `loading`: items go from the chests into the cart.
    /// Moves at most one item (`g()` in `TileLoaderItemBase`).
    pub fn run(
        &mut self,
        loading: bool,
        cart: Option<(u128, &mut dyn Cart)>,
        chests: &mut dyn Chests,
    ) -> Out {
        let mut out = Out::default();
        let Some((id, cart)) = cart else {
            if self.gate.arrive(None, &mut out) {
                self.moved.clear();
            }
            return out;
        };
        if self.gate.arrive(Some(id), &mut out) {
            self.moved.clear();
        }
        let slow = cart.slow();
        let powered_cart = cart.powered();
        let item = cart.item().to_string();
        let slots = cart.slots();
        if slots.is_empty() {
            if slow || powered_cart {
                self.gate.set(true, &mut out);
            }
            return out;
        }
        if self.gate.cart_send || mismatch(&self.cart_filters, &item) {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        }
        let mut mine = Inv(slots);
        let moved = if loading {
            self.step(chests, &mut mine)
        } else {
            self.step(&mut mine, chests)
        };
        if moved {
            self.gate.set(false, &mut out);
        }
        let complete = if loading {
            self.complete(chests, &mine)
        } else {
            self.complete(&mine, chests)
        };
        let settled = if loading {
            mine.full()
        } else {
            mine.total() == 0
        };
        let release = (!moved && !self.wait_till_complete) || complete || (!moved && settled);
        if (slow || powered_cart) && release {
            self.gate.set(true, &mut out);
        }
        out
    }

    fn distinct(&self) -> Vec<Filter> {
        let mut out: Vec<Filter> = Vec::new();
        for f in self.filters.iter().flatten() {
            if !out.iter().any(|g| g.id == f.id) {
                out.push(f.clone());
            }
        }
        out
    }

    fn moved_of(&self, id: &str) -> u32 {
        self.moved
            .iter()
            .find(|(i, _)| i == id)
            .map_or(0, |(_, n)| *n)
    }

    fn bump(&mut self, id: &str) {
        match self.moved.iter_mut().find(|(i, _)| i == id) {
            Some(entry) => entry.1 += 1,
            None => self.moved.push((id.to_string(), 1)),
        }
    }

    /// Moves one item (`go`): the first filter that is due and can move, else (Excess) one item that no
    /// filter names. With no filter, Transfer moves any one item.
    fn step(&mut self, from: &mut dyn Chests, to: &mut dyn Chests) -> bool {
        let wanted = self.distinct();
        if wanted.is_empty() {
            return self.mode == Mode::Transfer && self.go(from, to, None, &[]);
        }
        for f in &wanted {
            let due = match self.mode {
                Mode::Transfer => self.moved_of(&f.id) < f.count,
                Mode::Stock => to.count(&f.id) < f.count,
                Mode::Excess => from.count(&f.id) > f.count,
            };
            if due && self.go(from, to, Some(&f.id), &[]) {
                return true;
            }
        }
        if self.mode == Mode::Excess {
            let named: Vec<String> = wanted.iter().map(|f| f.id.clone()).collect();
            return self.go(from, to, None, &named);
        }
        false
    }

    /// Takes one item from `from` only when `to` has room for it, then puts it in `to`.
    fn go(
        &mut self,
        from: &mut dyn Chests,
        to: &mut dyn Chests,
        id: Option<&str>,
        not: &[String],
    ) -> bool {
        let Some(one) = from.peek(id, not) else {
            return false;
        };
        if !to.room(&one) || !from.take(&one) {
            return false;
        }
        to.put(&one);
        self.bump(&one.id);
        true
    }

    /// The mode's goal is met (`TRANSFER`, `STOCK` or `EXCESS` complete).
    fn complete(&self, from: &dyn Chests, to: &dyn Chests) -> bool {
        let wanted = self.distinct();
        match self.mode {
            Mode::Transfer => {
                !wanted.is_empty() && wanted.iter().all(|f| self.moved_of(&f.id) >= f.count)
            }
            Mode::Stock => wanted.iter().all(|f| to.count(&f.id) >= f.count),
            Mode::Excess => {
                let most: u32 = wanted.iter().map(|f| f.most).sum();
                wanted.iter().all(|f| from.count(&f.id) <= f.count) && from.total() <= most
            }
        }
    }
}

/// `TileItemLoader` (and `TileItemLoaderAdvanced`, which differs only in facing). Takes from the adjacent
/// chests and its own buffer into the cart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemLoader {
    pub rules: ItemRules,
}

impl ItemLoader {
    /// `buffer` is the loader's own slots; `adjacent` the inventories beside it.
    pub fn tick(
        &mut self,
        buffer: &mut [Slot],
        adjacent: &mut dyn Chests,
        cart: Option<(u128, &mut dyn Cart)>,
    ) -> Out {
        let mut chests = Both {
            own: Inv(buffer),
            adj: adjacent,
        };
        self.rules.run(true, cart, &mut chests)
    }
}

/// `TileItemUnloader` (and the advanced one). Takes from the cart into the adjacent chests or the buffer,
/// then flushes the buffer into the adjacent inventories.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemUnloader {
    pub rules: ItemRules,
}

impl ItemUnloader {
    pub fn tick(
        &mut self,
        buffer: &mut [Slot],
        adjacent: &mut dyn Chests,
        cart: Option<(u128, &mut dyn Cart)>,
    ) -> Out {
        let out = {
            let mut chests = Both {
                own: Inv(&mut *buffer),
                adj: &mut *adjacent,
            };
            self.rules.run(false, cart, &mut chests)
        };
        flush(buffer, adjacent);
        out
    }
}

/// `clearInv`: moves one buffered item into an adjacent inventory. False when none moved.
pub fn flush(buffer: &mut [Slot], adjacent: &mut dyn Chests) -> bool {
    let Some(one) = buffer.iter().flatten().next().map(|p| Pile {
        count: 1,
        ..p.clone()
    }) else {
        return false;
    };
    if !adjacent.room(&one) || !Inv(&mut *buffer).take(&one) {
        return false;
    }
    adjacent.put(&one)
}

/// `TileLoaderLiquidBase` pieces of the liquid loader: the arm, the cart filter and the release.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiquidLoader {
    /// Default true: wait while the cart is empty.
    pub wait_if_empty: bool,
    pub wait_till_full: bool,
    pub cart_filters: Vec<Option<String>>,
    pub gate: Gate,
    /// The arm's length, 0.0 to 1.0.
    pub pipe: f32,
    /// The tank cart is taking liquid this tick.
    pub filling: bool,
    /// The cart is full: the arm retracts, then the cart goes.
    reset: bool,
}

impl Default for LiquidLoader {
    fn default() -> Self {
        Self {
            wait_if_empty: true,
            wait_till_full: false,
            cart_filters: Vec::new(),
            gate: Gate::default(),
            pipe: 0.0,
            filling: false,
            reset: false,
        }
    }
}

impl LiquidLoader {
    /// One tick. `clock` counts ticks; `needs_pipe`: the cart is one block lower, so the arm must reach it.
    pub fn tick(
        &mut self,
        clock: u64,
        ports: FluidPorts,
        cart: Option<(u128, &mut dyn Cart)>,
        needs_pipe: bool,
    ) -> Out {
        let mut out = Out::default();
        let FluidPorts {
            tank,
            slots,
            others,
            containers,
        } = ports;
        spill(slots, containers, &mut out);
        if clock.is_multiple_of(PROCESS_EVERY) {
            if let Some((liquid, amount, empty)) =
                slots[0].clone().and_then(|p| containers.emptied(&p.id))
            {
                let takes = accepts(tank, Some(liquid.as_str()));
                if takes && tank.amount + amount <= tank.capacity && fits(&slots[1], &empty) {
                    shrink(&mut slots[0], 1);
                    put(&mut slots[1], &empty);
                    tank.liquid = Some(liquid);
                    tank.amount += amount;
                }
            }
        }
        for other in others.iter_mut() {
            move_fluid(other, tank, LIQUID_PULL);
        }
        let extend = needs_pipe && !self.reset;
        self.pipe = if extend {
            (self.pipe + PIPE_STEP).min(1.0)
        } else {
            (self.pipe - PIPE_STEP).max(0.0)
        };
        out.pipe = Some(self.pipe);
        self.filling = false;
        let Some((id, cart)) = cart else {
            self.reset = false;
            self.gate.arrive(None, &mut out);
            return out;
        };
        if self.gate.arrive(Some(id), &mut out) {
            self.reset = false;
        }
        let slow = cart.slow();
        let send = self.gate.cart_send || mismatch(&self.cart_filters, cart.item());
        let Some(ct) = cart.tank() else {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        };
        if send {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        }
        let can = accepts(ct, tank.liquid.as_deref()) && (!needs_pipe || self.pipe >= 1.0);
        let flow = if can {
            move_fluid(tank, ct, CART_FILL_RATE)
        } else {
            0.0
        };
        self.filling = flow > 0.0;
        let full = ct.amount >= ct.capacity;
        if full {
            self.reset = true;
        }
        let other_liquid = ct.amount > 0.0 && ct.liquid.as_deref() != tank.liquid.as_deref();
        let leave = other_liquid
            || (!self.wait_till_full && ct.amount > 0.0)
            || (!self.wait_if_empty && !self.wait_till_full && ct.amount <= 0.0)
            || full;
        if slow && flow <= 0.0 && self.pipe <= 0.0 && leave {
            self.gate.set(true, &mut out);
        }
        out
    }
}

/// `TileLiquidUnloader`: pushes its tank to the neighbours (not UP) and drains a tank cart above it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiquidUnloader {
    /// Default true: wait until the cart is empty (or has no filter liquid left).
    pub wait_till_empty: bool,
    /// The liquid it drains; `None` takes any.
    pub filter: Option<String>,
    pub gate: Gate,
}

impl Default for LiquidUnloader {
    fn default() -> Self {
        Self {
            wait_till_empty: true,
            filter: None,
            gate: Gate::default(),
        }
    }
}

impl LiquidUnloader {
    /// One tick. `ports.others` are the neighbouring tanks it pushes to.
    pub fn tick(
        &mut self,
        clock: u64,
        ports: FluidPorts,
        cart: Option<(u128, &mut dyn Cart)>,
    ) -> Out {
        let mut out = Out::default();
        let FluidPorts {
            tank,
            slots,
            others,
            containers,
        } = ports;
        spill(slots, containers, &mut out);
        if clock.is_multiple_of(PROCESS_EVERY) {
            if let (Some(p), Some(liquid)) = (slots[0].clone(), tank.liquid.clone()) {
                if let Some((amount, full)) = containers.filled(&p.id, &liquid) {
                    if tank.amount >= amount && fits(&slots[1], &full) {
                        shrink(&mut slots[0], 1);
                        put(&mut slots[1], &full);
                        tank.amount -= amount;
                        if tank.amount <= 0.0 {
                            tank.amount = 0.0;
                            tank.liquid = None;
                        }
                    }
                }
            }
        }
        for other in others.iter_mut() {
            move_fluid(tank, other, LIQUID_PUSH);
        }
        let Some((id, cart)) = cart else {
            self.gate.arrive(None, &mut out);
            return out;
        };
        self.gate.arrive(Some(id), &mut out);
        let slow = cart.slow();
        let Some(ct) = cart.tank() else {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        };
        let drains = match &self.filter {
            Some(f) => ct.liquid.as_deref() == Some(f.as_str()),
            None => true,
        };
        let flow = if drains {
            move_fluid(ct, tank, CART_FILL_RATE)
        } else {
            0.0
        };
        if flow > 0.0 {
            self.gate.set(false, &mut out);
        } else if slow {
            let no_filter_left =
                self.filter.is_some() && ct.liquid.as_deref() != self.filter.as_deref();
            if !self.wait_till_empty || ct.amount <= 0.0 || no_filter_left {
                self.gate.set(true, &mut out);
            }
        }
        out
    }
}

/// `TileLoaderEnergyBase` upgrades, counted from the upgrade slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upgrades {
    pub storage: u32,
    pub overclock: u32,
    pub transformer: u32,
    pub lapotron: u32,
}

/// Which upgrade an item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upgrade {
    Storage,
    Overclock,
    Transformer,
    Lapotron,
}

impl Upgrades {
    /// Sums the stacks of each upgrade kind; overclockers stop at `OVERCLOCK_CAP`, lapotrons at `LAPOTRON_CAP`.
    pub fn tally(slots: &[Slot], kind: &dyn Fn(&str) -> Option<Upgrade>) -> Self {
        let mut up = Self::default();
        for p in slots.iter().flatten() {
            match kind(&p.id) {
                Some(Upgrade::Storage) => up.storage += p.count,
                Some(Upgrade::Overclock) => up.overclock += p.count,
                Some(Upgrade::Transformer) => up.transformer += p.count,
                Some(Upgrade::Lapotron) => up.lapotron += p.count,
                None => {}
            }
        }
        up.overclock = up.overclock.min(OVERCLOCK_CAP);
        up.lapotron = up.lapotron.min(LAPOTRON_CAP);
        up
    }

    pub fn capacity(&self) -> f32 {
        ENERGY_BASE + STORAGE_STEP * self.storage as f32 + LAPOTRON_STEP * self.lapotron as f32
    }

    /// The machine's tier: 2 plus transformers.
    pub fn tier(&self) -> u32 {
        2 + self.transformer
    }

    /// EU per tick the loader takes from its buffer for a cart with `limit`.
    pub fn usage(&self, limit: f32) -> f32 {
        limit * OVERCLOCK_USE.powi(self.overclock as i32)
    }

    /// EU per tick the loader moves into the cart for a `limit`.
    pub fn injection(&self, limit: f32) -> f32 {
        limit * OVERCLOCK_INJECT.powi(self.overclock as i32)
    }

    /// The most EU one packet carries.
    pub fn packet(&self) -> f32 {
        if self.transformer > 0 {
            EU_PACKET_TRANSFORMER
        } else {
            EU_PACKET
        }
    }
}

/// An energy packet offered to the loader: how much it took and whether it explodes.
/// `TileEnergyLoader`: over the packet limit with no transformer, it explodes (`k.a(..., 2.0F, true)`).
pub fn receive(energy: &mut f32, eu: f32, up: &Upgrades) -> (f32, bool) {
    if eu > up.packet() {
        return (0.0, up.transformer == 0);
    }
    let taken = eu.min((up.capacity() - *energy).max(0.0));
    *energy += taken;
    (taken, false)
}

/// `TileEnergyLoader`: charges a cart from the buffer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnergyLoader {
    /// Default true.
    pub wait_if_empty: bool,
    pub wait_till_full: bool,
    pub gate: Gate,
}

impl Default for EnergyLoader {
    fn default() -> Self {
        Self {
            wait_if_empty: true,
            wait_till_full: false,
            gate: Gate::default(),
        }
    }
}

impl EnergyLoader {
    /// One tick. `energy` is the buffer; the charge and discharge of the item slots is not here.
    pub fn tick(
        &mut self,
        energy: &mut f32,
        up: &Upgrades,
        cart: Option<(u128, &mut dyn Cart)>,
    ) -> Out {
        let mut out = Out::default();
        let Some((id, cart)) = cart else {
            self.gate.arrive(None, &mut out);
            return out;
        };
        self.gate.arrive(Some(id), &mut out);
        let slow = cart.slow();
        let send = self.gate.cart_send;
        let Some(ec) = cart.energy().filter(|_| !send) else {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        };
        if ec.tier > up.tier() {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        }
        let usage = up.usage(ec.limit);
        let inject = up.injection(ec.limit);
        if *energy > 0.0 && ec.stored < ec.capacity && usage > 0.0 {
            let draw = usage.min(*energy);
            let give = (draw / usage * inject).min(ec.capacity - ec.stored);
            *energy -= draw;
            ec.stored += give;
        }
        let done = (!self.wait_till_full && ec.stored > 0.0)
            || (!self.wait_if_empty && !self.wait_till_full && ec.stored <= 0.0)
            || ec.stored >= ec.capacity;
        if slow && done {
            self.gate.set(true, &mut out);
        }
        out
    }
}

/// `TileEnergyUnloader`: draws a cart's energy into the buffer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnergyUnloader {
    /// Default true: release only when the cart is empty.
    pub wait_till_empty: bool,
    pub gate: Gate,
}

impl Default for EnergyUnloader {
    fn default() -> Self {
        Self {
            wait_till_empty: true,
            gate: Gate::default(),
        }
    }
}

impl EnergyUnloader {
    pub fn tick(
        &mut self,
        energy: &mut f32,
        up: &Upgrades,
        cart: Option<(u128, &mut dyn Cart)>,
    ) -> Out {
        let mut out = Out::default();
        let Some((id, cart)) = cart else {
            self.gate.arrive(None, &mut out);
            return out;
        };
        self.gate.arrive(Some(id), &mut out);
        let slow = cart.slow();
        let send = self.gate.cart_send;
        let Some(ec) = cart.energy().filter(|_| !send) else {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        };
        if ec.tier > up.tier() {
            if slow {
                self.gate.set(true, &mut out);
            }
            return out;
        }
        let cap = up.capacity();
        let usage = up.usage(ec.limit);
        let inject = up.injection(ec.limit);
        let mut extracted = 0.0;
        if *energy < cap && ec.stored > 0.0 && usage > 0.0 {
            let take = usage.min(ec.stored);
            let add = (take / usage * inject).min(cap - *energy);
            ec.stored -= take;
            *energy += add;
            extracted = take;
        }
        let release = if self.wait_till_empty {
            ec.stored <= 0.0
        } else {
            extracted <= 0.0 || ec.stored <= 0.0
        };
        if slow && release {
            self.gate.set(true, &mut out);
        }
        out
    }
}

/// What is in front of a cart dispenser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Front {
    Empty,
    /// A cart, with the item it drops as.
    Cart(Pile),
}

/// `TileDispenserCart`: on a rising redstone edge, throws out the non-cart items, places the first
/// minecart item, or picks up the cart in front.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CartDispenser {
    /// The redstone it last saw.
    pub powered: bool,
    /// Ticks since its last spawn, saturating.
    pub time: u32,
    /// Minimum ticks between spawns (config seconds x 20).
    pub delay: u32,
}

impl CartDispenser {
    /// One tick with the redstone `redstone`. `is_cart` says whether an item id is a minecart item.
    pub fn tick(
        &mut self,
        redstone: bool,
        slots: &mut [Slot],
        front: Front,
        is_cart: &dyn Fn(&str) -> bool,
    ) -> Out {
        let mut out = Out::default();
        self.time = self.time.saturating_add(1);
        let rising = redstone && !self.powered;
        self.powered = redstone;
        if !rising {
            return out;
        }
        match front {
            Front::Cart(item) => {
                let one = Pile { count: 1, ..item };
                if Inv(&mut *slots).put(&one) {
                    out.pick_up = true;
                }
            }
            Front::Empty if self.time > self.delay => {
                for slot in slots.iter_mut() {
                    if let Some(p) = slot.clone().filter(|p| !is_cart(&p.id)) {
                        *slot = None;
                        out.eject.push(p);
                    }
                }
                if let Some(i) = slots
                    .iter()
                    .position(|s| matches!(s, Some(p) if is_cart(&p.id)))
                {
                    if let Some(p) = slots[i].clone() {
                        shrink(&mut slots[i], 1);
                        out.place = Some(Pile { count: 1, ..p });
                        self.time = 0;
                    }
                }
            }
            Front::Empty => {}
        }
        out
    }
}

/// `TileDispenserTrain`: a pattern of minecart types it spawns in order, linked into one train.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TrainDispenser {
    /// Pattern (phantom): the minecart item id per step.
    pub pattern: Vec<Option<String>>,
    pub powered: bool,
    /// A train is being spawned, one cart every `DISPENSER_EVERY` ticks.
    pub spawning: bool,
    /// The next pattern step.
    pub index: usize,
    /// Ticks since the last spawn, saturating.
    pub time: u32,
    /// Minimum ticks between trains (config seconds x 20).
    pub delay: u32,
}

impl TrainDispenser {
    /// `addItem` for pipes: refused while the pattern is empty.
    pub fn accepts_pipe(&self) -> bool {
        self.pattern.iter().any(Option::is_some)
    }

    /// `extractItem` for pipes: a buffered item the pattern does not use (surplus only).
    pub fn surplus<'a>(&self, buffer: &'a [Slot]) -> Option<&'a Pile> {
        buffer
            .iter()
            .flatten()
            .find(|p| !self.pattern.iter().flatten().any(|q| *q == p.id))
    }

    /// `canBuildTrain`: the buffer holds every pattern item, counting repeats.
    fn ready(&self, buffer: &[Slot], kind: &dyn Fn(&str, &str) -> bool) -> bool {
        self.accepts_pipe()
            && self.pattern.iter().flatten().all(|want| {
                let need = self.pattern.iter().flatten().filter(|q| *q == want).count() as u32;
                let have: u32 = buffer
                    .iter()
                    .flatten()
                    .filter(|p| kind(want.as_str(), &p.id))
                    .map(|p| p.count)
                    .sum();
                have >= need
            })
    }

    /// One tick. `front_free`: no cart in front. `kind(pattern id, buffer id)` says whether a buffered
    /// item may stand for a pattern step (the same item, or any anchor for an anchor step).
    pub fn tick(
        &mut self,
        clock: u64,
        redstone: bool,
        buffer: &mut [Slot],
        front_free: bool,
        kind: &dyn Fn(&str, &str) -> bool,
    ) -> Out {
        let mut out = Out::default();
        self.time = self.time.saturating_add(1);
        let rising = redstone && !self.powered;
        self.powered = redstone;
        if rising
            && front_free
            && !self.spawning
            && self.time > self.delay
            && self.ready(buffer, kind)
        {
            self.spawning = true;
        }
        if !(self.spawning && front_free && clock.is_multiple_of(DISPENSER_EVERY)) {
            return out;
        }
        let Some(want) = self.pattern.get(self.index).cloned().flatten() else {
            self.restart();
            return out;
        };
        let Some(i) = buffer
            .iter()
            .position(|s| matches!(s, Some(p) if kind(want.as_str(), &p.id)))
        else {
            return out;
        };
        if let Some(p) = buffer[i].clone() {
            shrink(&mut buffer[i], 1);
            out.place = Some(Pile { count: 1, ..p });
            out.link = self.index > 0;
        }
        out
    }

    /// The engine's answer to `Out::place`. Placed moves the pattern on; not placed puts the item back.
    pub fn placed(&mut self, ok: bool, buffer: &mut [Slot], one: Pile) {
        if !ok {
            Inv(&mut *buffer).put(&one);
            return;
        }
        self.index += 1;
        if self.index >= self.pattern.len() {
            self.restart();
        }
    }

    fn restart(&mut self) {
        self.index = 0;
        self.spawning = false;
        self.time = 0;
    }
}

/// An electric item's store (`ElectricItem`): the most EU it holds and the tier it charges at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Battery {
    pub capacity: f32,
    pub tier: u32,
}

/// Charges an item from the buffer (`ElectricItem.charge` at the machine's tier). `held` is the EU in the
/// item. Returns the EU taken from the buffer, which is what the item took.
pub fn charge_item(energy: &mut f32, held: &mut f32, spec: Battery, tier: u32) -> f32 {
    if spec.tier > tier {
        return 0.0;
    }
    let take = (spec.capacity - *held).max(0.0).min(*energy);
    *held += take;
    *energy -= take;
    take
}

/// Discharges an item into the buffer, up to the buffer's room under `capacity`. Returns the EU given.
pub fn discharge_item(
    energy: &mut f32,
    capacity: f32,
    held: &mut f32,
    spec: Battery,
    tier: u32,
) -> f32 {
    if spec.tier > tier {
        return 0.0;
    }
    let give = (*held).min((capacity - *energy).max(0.0));
    *held -= give;
    *energy += give;
    give
}
