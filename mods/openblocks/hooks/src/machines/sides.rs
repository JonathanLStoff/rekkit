//! What the machines share in the world: the saved sides, flags and tank, moving items and XP
//! liquid through the chosen sides, and letting others do so (`SidedInventoryAdapter`,
//! `SidedFluidHandler`, `ItemDistribution`, `GenericTank`).

use mod_api::*;
use ox::machines::sides::{self, SideConfig, bits, from_bits, has, toggle_flag};
use ox::machines::tabs::{Change, Tab};
use ox::xp::tank_fluid::{FluidTank, fill_column};
use ox::xp::xpjuice;
use rekkit_hooks::game::{Game, face};

use crate::paint::paint_brush::number;
use crate::xp::tank::{SAVED as TANK, save, saved};

/// A side as the domain crate names it.
pub type Side = sides::Direction;

/// The machines' flags, under the original's name.
pub const FLAGS: &str = "automaticSlots";

pub fn set(data: &Compound, name: &str) -> SideConfig {
    from_bits(number(data, name).unwrap_or(0) as u8)
}

pub fn write_set(data: &mut Compound, name: &str, set: &SideConfig) {
    data.insert(name.into(), Tag::Byte(bits(set) as i8));
}

pub fn flags(data: &Compound) -> u8 {
    number(data, FLAGS).unwrap_or(0) as u8
}

pub fn write_flags(data: &mut Compound, flags: u8) {
    data.insert(FLAGS.into(), Tag::Byte(flags as i8));
}

/// The machine's tank of `size` mB; another fluid than XP is none.
pub fn tank(data: &Compound, size: u32) -> FluidTank {
    let held = match data.get(&TANK.into()) {
        Some(Tag::Compound(tank)) => saved(tank, size),
        _ => FluidTank::new(size),
    };
    if held.fluid_id() == Some(xpjuice::ID) {
        held
    } else {
        FluidTank::new(size)
    }
}

pub fn write_tank(data: &mut Compound, tank: &FluidTank) {
    let mut saved = Compound::new();
    save(&mut saved, tank);
    data.insert(TANK.into(), Tag::Compound(saved));
}

/// The tank for a client. It keeps every entry it is not sent, so an empty one says so.
pub fn send_tank(data: &mut Compound, tank: &FluidTank) {
    let mut sent = Compound::new();
    let fluid = tank.fluid_id().map_or("", xpjuice::saved_name);
    sent.insert("FluidName".into(), Tag::String(fluid.into()));
    sent.insert("Amount".into(), Tag::Int(tank.amount_mb() as i32));
    data.insert(TANK.into(), Tag::Compound(sent));
}

pub fn space(tank: &FluidTank) -> u32 {
    tank.capacity_mb.saturating_sub(tank.amount_mb())
}

/// What went in.
pub fn fill(tank: &mut FluidTank, mb: u32) -> u32 {
    fill_column(std::slice::from_mut(tank), xpjuice::ID, mb)
}

/// Does what the tabs' button `button` asks for; false when it asks for nothing.
pub fn change(data: &mut Compound, sets: &[&str], tabs: &[Tab], button: i32) -> bool {
    match Change::of_button(button) {
        Some(Change::Side(tab, side)) => {
            let Some(name) = sets.get(tab) else {
                return false;
            };
            let mut chosen = set(data, name);
            sides::toggle(&mut chosen, side);
            write_set(data, name, &chosen);
        }
        Some(Change::Flag(tab)) => {
            let Some(number) = tabs.get(tab).and_then(|tab| tab.flag) else {
                return false;
            };
            write_flags(data, toggle_flag(flags(data), number));
        }
        None => return false,
    }
    true
}

/// The chosen sides in a chance order.
pub fn shuffled(game: &mut Game, set: &SideConfig) -> Vec<Side> {
    let level = game.level;
    let drawn = level.with_random(game.host, |random| {
        sides::shuffled(set, |n| {
            let drawn = random.next_int_bound(i32::try_from(n).unwrap_or(1).max(1));
            drawn.ok().and_then(|n| u32::try_from(n).ok()).unwrap_or(0)
        })
    });
    drawn.unwrap_or_else(|| sides::shuffled(set, |_| 0))
}

/// The loaded place beside `pos`.
fn beside(game: &Game, pos: [i32; 3], side: Side) -> Option<[i32; 3]> {
    let step = side.offset();
    let at = std::array::from_fn(|i| pos[i] + step[i]);
    game.is_loaded(at).then_some(at)
}

type Items = Capability<dyn ResourceHandler<ItemResource>>;

fn items_beside(game: &mut Game, pos: [i32; 3], side: Side) -> Option<Items> {
    let at = beside(game, pos, side)?;
    let level = game.level;
    level.capability(game.host, &ITEMS, at, Some(face(side.opposite())))
}

/// Puts up to `most` of `stack` into the first neighbour on a side of `set` that takes some;
/// how many went. The caller takes them off its own stack.
pub fn put_out(
    game: &mut Game,
    pos: [i32; 3],
    set: &SideConfig,
    stack: &ItemStack,
    most: u32,
) -> u32 {
    let (resource, most) = (ItemResource::of(stack), most.min(stack.count()));
    for side in shuffled(game, set) {
        let Some(items) = items_beside(game, pos, side) else {
            continue;
        };
        let went = game.host.transaction(|host, tx| {
            let mut left = most;
            for slot in 0..items.size(host) {
                if left == 0 {
                    break;
                }
                left -= items.insert(host, tx, slot, &resource, left).min(left);
            }
            Ok::<_, ()>(most - left)
        });
        match went {
            Ok(went) if went > 0 => return went,
            _ => {}
        }
    }
    0
}

/// `put_out` for the machine's own slot.
pub fn put_out_of(
    game: &mut Game,
    pos: [i32; 3],
    set: &SideConfig,
    slot: &mut Option<ItemStack>,
    most: u32,
) -> bool {
    let Some(stack) = slot.as_ref() else {
        return false;
    };
    let went = put_out(game, pos, set, stack, most);
    if went > 0 {
        *slot = slot.take().and_then(|stack| stack.shrink(went));
    }
    went > 0
}

/// Takes one item that is `wanted` out of the first neighbour on a side of `set` that gives one.
pub fn take_one(
    game: &mut Game,
    pos: [i32; 3],
    set: &SideConfig,
    wanted: impl Fn(&dyn Host, &ItemStack) -> bool,
) -> Option<ItemStack> {
    for side in shuffled(game, set) {
        let Some(items) = items_beside(game, pos, side) else {
            continue;
        };
        for slot in 0..items.size(game.host) {
            if items.amount(game.host, slot) == 0 {
                continue;
            }
            let Some(resource) = items.resource(game.host, slot) else {
                continue;
            };
            let Some(one) = resource.to_stack(1).filter(|one| wanted(&*game.host, one)) else {
                continue;
            };
            let host = &mut *game.host;
            let came = host
                .transaction(|host, tx| Ok::<_, ()>(items.extract(host, tx, slot, &resource, 1)));
            if came == Ok(1) {
                return Some(one);
            }
        }
    }
    None
}

/// Fills `tank` with up to `most` mB of XP liquid from the neighbours on the sides of `set`.
pub fn drink(
    game: &mut Game,
    pos: [i32; 3],
    set: &SideConfig,
    tank: &mut FluidTank,
    most: u32,
) -> bool {
    let wanted = most.min(space(tank));
    let mut left = wanted;
    if left == 0 || bits(set) == 0 {
        return false;
    }
    for side in shuffled(game, set) {
        let Some(at) = beside(game, pos, side) else {
            continue;
        };
        let level = game.level;
        let Some(tanks) = level.capability(game.host, &FLUIDS, at, Some(face(side.opposite())))
        else {
            continue;
        };
        for i in 0..tanks.size(game.host) {
            if left == 0 {
                break;
            }
            let Some(fluid) = tanks
                .resource(game.host, i)
                .filter(|f| is_xp(&*game.host, f))
            else {
                continue;
            };
            let host = &mut *game.host;
            let came =
                host.transaction(|host, tx| Ok::<_, ()>(tanks.extract(host, tx, i, &fluid, left)));
            let came = came.unwrap_or(0).min(left);
            left -= came;
            fill(tank, came);
        }
    }
    left < wanted
}

/// Gives up to `most` mB of `tank` to the neighbours on the sides of `set`, one after the other.
pub fn pour(
    game: &mut Game,
    pos: [i32; 3],
    set: &SideConfig,
    tank: &mut FluidTank,
    most: u32,
) -> bool {
    let offered = most.min(tank.amount_mb());
    let mut left = offered;
    if left == 0 || bits(set) == 0 {
        return false;
    }
    for side in shuffled(game, set) {
        if left == 0 {
            break;
        }
        if let Some(at) = beside(game, pos, side) {
            let into = face(side.opposite());
            left -= game.fill_fluid(at, into, xpjuice::ID, left, true).min(left);
        }
    }
    tank.drain(offered - left, true);
    left < offered
}

fn is_xp(host: &dyn Host, fluid: &FluidResource) -> bool {
    let key = fluid.fluid().key();
    key.is_some_and(|key| key.id(host) == xpjuice::ID)
}

/// How many of `stack` lie in one slot.
pub fn stack_limit(host: &dyn Host, stack: &ItemStack) -> u32 {
    let own = stack.components().and_then(|patch| {
        let own = number(patch.as_nbt(), "minecraft:max_stack_size")?;
        u32::try_from(own).ok().filter(|own| *own > 0)
    });
    let most = own.or_else(|| host.max_stack_size(stack.item()));
    most.unwrap_or(1).min(64)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    In,
    Out,
}

/// What others may do through a machine's sides. A side that is not known does nothing.
pub struct Sided {
    /// Each slot, the set of sides it is reached from, and whether items go in or out there.
    pub slots: &'static [(usize, &'static str, Way)],
    /// The same of the tank.
    pub tank: (&'static str, Way),
    /// What the tank holds, by the setting `xpToLiquidRatio`.
    pub size: fn(i32) -> u32,
}

impl Sided {
    /// Opens the slots and the tank of block entity `entity` to pipes, hoppers and droppers. The
    /// block's own `ModContainer` has to give every slot to every face.
    pub fn register(&'static self, r: &mut dyn Registrar, entity: &BlockEntityTypeKey) {
        self.register_fitting(r, entity, |_, _, _| true);
    }

    /// `register` for a machine whose slots take only what `fits`; `can_place_item` has no world
    /// to ask.
    pub fn register_fitting(
        &'static self,
        r: &mut dyn Registrar,
        entity: &BlockEntityTypeKey,
        fits: Fits,
    ) {
        r.block_entity_capability_before_game(&ITEMS, entity, move |_, at| {
            at.side?;
            Some(Box::new(Slots {
                at,
                rules: self,
                fits,
            }))
        });
        r.block_entity_capability(&FLUIDS, entity, move |_, at| {
            Some(Box::new(Tank { at, rules: self }))
        });
    }
}

/// Whether the machine at `at` has the asked side among the sides of `name`.
fn reaches(host: &dyn Host, at: BlockSide, name: &str) -> bool {
    let Some(side) = at.side.and_then(|side| Side::ALL.get(side as usize)) else {
        return false;
    };
    let entity = host.block_entity(at.level, at.pos);
    let data = entity.and_then(|entity| entity.data(host));
    data.is_some_and(|data| has(&set(&data, name), *side))
}

/// Whether a slot takes a stack.
pub type Fits = fn(&dyn Host, usize, &ItemStack) -> bool;

struct Slots {
    at: BlockSide,
    rules: &'static Sided,
    fits: Fits,
}

impl Slots {
    /// The engine's own handler of all the slots.
    fn all(&self, host: &mut dyn ServerHost) -> Option<Items> {
        self.at.level.capability(host, &ITEMS, self.at.pos, None)
    }

    fn way(&self, host: &dyn Host, slot: usize) -> Option<Way> {
        let mut rules = self.rules.slots.iter();
        let (_, name, way) = rules.find(|(own, ..)| *own == slot)?;
        reaches(host, self.at, name).then_some(*way)
    }

    fn takes(&self, host: &dyn Host, slot: usize, item: &ItemResource) -> bool {
        self.way(host, slot) == Some(Way::In)
            && item
                .to_stack(1)
                .is_some_and(|one| (self.fits)(host, slot, &one))
    }
}

impl ResourceHandler<ItemResource> for Slots {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        self.rules.slots.len()
    }

    fn resource(&self, host: &mut dyn ServerHost, slot: usize) -> Option<ItemResource> {
        self.way(&*host, slot)?;
        self.all(host)?.resource(host, slot)
    }

    fn amount(&self, host: &mut dyn ServerHost, slot: usize) -> u32 {
        if self.way(&*host, slot).is_none() {
            return 0;
        }
        self.all(host).map_or(0, |all| all.amount(host, slot))
    }

    fn capacity(&self, host: &mut dyn ServerHost, slot: usize, item: &ItemResource) -> u32 {
        if !self.takes(&*host, slot, item) {
            return 0;
        }
        self.all(host)
            .map_or(0, |all| all.capacity(host, slot, item))
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        slot: usize,
        item: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.takes(&*host, slot, item) {
            return 0;
        }
        let all = self.all(host);
        all.map_or(0, |all| all.insert(host, tx, slot, item, amount))
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        slot: usize,
        item: &ItemResource,
        amount: u32,
    ) -> u32 {
        if self.way(&*host, slot) != Some(Way::Out) {
            return 0;
        }
        let all = self.all(host);
        all.map_or(0, |all| all.extract(host, tx, slot, item, amount))
    }
}

struct Tank {
    at: BlockSide,
    rules: &'static Sided,
}

impl Tank {
    fn held(&self, host: &dyn Host) -> FluidTank {
        let ratio = ox::base::config::settings().features.xp_to_liquid_ratio;
        let size = (self.rules.size)(ratio);
        let entity = host.block_entity(self.at.level, self.at.pos);
        let data = entity.and_then(|entity| entity.data(host));
        data.map_or_else(|| FluidTank::new(size), |data| tank(&data, size))
    }

    fn goes(&self, host: &dyn Host, way: Way) -> bool {
        let (name, own) = self.rules.tank;
        own == way && reaches(host, self.at, name)
    }

    fn store(&self, host: &mut dyn ServerHost, tank: &FluidTank) {
        let mut game = Game::at(host, self.at.level);
        game.native_with_mod_block_entity(self.at.pos, |entity| {
            write_tank(&mut entity.nbt, tank);
        });
        game.sync(self.at.pos);
    }
}

impl ResourceHandler<FluidResource> for Tank {
    fn size(&self, _: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, _: usize) -> Option<FluidResource> {
        let held = self.held(&*host);
        crate::xp::tank::resource(host, &held)
    }

    fn amount(&self, host: &mut dyn ServerHost, _: usize) -> u32 {
        self.held(&*host).amount_mb()
    }

    fn capacity(&self, host: &mut dyn ServerHost, _: usize, fluid: &FluidResource) -> u32 {
        if is_xp(&*host, fluid) {
            self.held(&*host).capacity_mb
        } else {
            0
        }
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        if !is_xp(&*host, fluid) || !self.goes(&*host, Way::In) {
            return 0;
        }
        let mut held = self.held(&*host);
        let went = fill(&mut held, amount);
        if went > 0 {
            self.store(host, &held);
        }
        went
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        _: &Transaction,
        _: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        if !is_xp(&*host, fluid) || !self.goes(&*host, Way::Out) {
            return 0;
        }
        let mut held = self.held(&*host);
        let came = held.drain(amount, true).map_or(0, |came| came.amount_mb);
        if came > 0 {
            self.store(host, &held);
        }
        came
    }
}
