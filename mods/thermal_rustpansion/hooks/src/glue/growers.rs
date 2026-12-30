//! The atmospheric accumulator and the phytogenic insolator. Each keeps its machine in the block entity and
//! its tank in the engine's fluid storage, and ticks on the server. The accumulator makes water from the
//! sources around it and takes no power; the insolator takes RF from any side, grows plants from a plant and
//! a fertilizer, and moves items only through the side states its rules open.

use super::keeps;
use super::machines;
use super::screens::{self, Key};
use super::sides;
use mod_api::*;
use rekkit_core::fluid::FluidStack;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::side::Direction as Side;
use rekkit_core::util::XorShift64;
use rekkit_hooks::game::face;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, Stack, machine};
use std::cell::Cell;
use thermal::accumulator::{Accumulator, Surroundings};
use thermal::augment;
use thermal::fluid_machine;
use thermal::insolator::{self, Insolator};
use thermal::machine::{Step, TickInput, Tier};

const WATER: &str = "minecraft:water";

/// The two blocks, by name.
#[derive(Clone, Copy, PartialEq)]
pub enum Grower {
    Accumulator,
    Insolator,
}

const NAMES: [(&str, Grower); 2] = [
    ("accumulator", Grower::Accumulator),
    ("insolator", Grower::Insolator),
];

/// The insolator's slots that take items by hand or from a neighbour, and those it gives out.
const INSERT_SLOTS: [usize; 2] = [0, 1];
const EXTRACT_SLOTS: [usize; 4] = [0, 1, 2, 3];
const INSOLATOR_SLOTS: usize = 5;
/// The one Nether biome of the original is five today.
const NETHER_BIOMES: [&str; 5] = [
    "minecraft:nether_wastes",
    "minecraft:soul_sand_valley",
    "minecraft:crimson_forest",
    "minecraft:warped_forest",
    "minecraft:basalt_deltas",
];

/// The front of the block faces the placer (the same yaw rule as fluid_machines.rs).
fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

fn neighbour(pos: [i32; 3], dir: Side) -> [i32; 3] {
    let [x, y, z] = dir.offset();
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

fn side_of(face: mod_api::Direction) -> Side {
    use mod_api::Direction as Face;
    match face {
        Face::Down => Side::Down,
        Face::Up => Side::Up,
        Face::North => Side::North,
        Face::South => Side::South,
        Face::West => Side::West,
        Face::East => Side::East,
    }
}

/// The accumulator as its block entity holds it. Its tank is the one the block entity saved.
fn load_accumulator(nbt: &Compound) -> Accumulator {
    let mut machine =
        machine::load::<Accumulator>(nbt).unwrap_or_else(|| Accumulator::new(Tier::Basic));
    machine.tank = machine::tank(nbt, 0, machine.capacity_mb());
    machine
}

/// The insolator as its block entity holds it, its tank as saved.
fn load_insolator(nbt: &Compound) -> Insolator {
    let mut machine =
        machine::load::<Insolator>(nbt).unwrap_or_else(|| Insolator::new(Tier::Basic));
    machine.tank = machine::tank(nbt, 0, machine.tank.capacity_mb);
    machine
}

fn accumulator_at(host: &mut dyn ServerHost, at: BlockSide) -> Accumulator {
    Game::at(host, at.level)
        .native_with_mod_block_entity(at.pos, |other| load_accumulator(&other.nbt))
        .unwrap_or_else(|| Accumulator::new(Tier::Basic))
}

fn insolator_at(host: &mut dyn ServerHost, at: BlockSide) -> Insolator {
    Game::at(host, at.level)
        .native_with_mod_block_entity(at.pos, |other| load_insolator(&other.nbt))
        .unwrap_or_else(|| Insolator::new(Tier::Basic))
}

/// The screen's numbers for the accumulator: the tank's fluid code and its height in pixels of 47.
fn shown_accumulator(machine: &Accumulator) -> Vec<i32> {
    let (code, px) = tank_figures(&machine.tank);
    let mut data =
        super::screens::with_sides(vec![code, px], machine.sides, machine.flags.reconfig_sides);
    data.push(super::screens::redstone_data(
        machine.flags.redstone_control,
        machine.redstone,
    ));
    data
}

/// The screen's numbers for the insolator: energy px (of 48), progress px (of 24), the tank's fluid code
/// and height px (of 47), and the lock.
fn shown_insolator(machine: &Insolator) -> Vec<i32> {
    let energy = &machine.energy;
    let energy_px = super::screens::px(
        energy.stored_rf,
        energy.capacity_rf,
        super::screens::ENERGY_PX,
    );
    let (code, px) = tank_figures(&machine.tank);
    let mut data = super::screens::with_sides(
        vec![
            energy_px,
            machine.progress_scaled(24) as i32,
            code,
            px,
            i32::from(machine.locked),
            machine.speed_scaled(16) as i32,
        ],
        machine.sides,
        machine.flags.reconfig_sides,
    );
    data.push(super::screens::redstone_data(
        machine.flags.redstone_control,
        machine.redstone,
    ));
    data
}

fn tank_figures(tank: &rekkit_core::fluid::FluidTank) -> (i32, i32) {
    let code = tank.fluid_id().map_or(0, fluid_machine::fluid_code);
    let px = super::screens::px(
        u64::from(tank.amount_mb()),
        u64::from(tank.capacity_mb),
        super::screens::TANK_PX,
    );
    (code, px)
}

/// The water sources (metadata 0) on the six faces of the block.
fn water_sources(game: &Game, pos: [i32; 3]) -> u8 {
    Side::ALL
        .into_iter()
        .filter(|&dir| {
            let near = neighbour(pos, dir);
            game.native_block(near) == WATER
                && game.native_block_property(near, "level").as_deref() == Some("0")
        })
        .count() as u8
}

/// What the accumulator reads around it: the sources, rain on open sky (the sky light above it), and the
/// biome.
fn surroundings(game: &Game, pos: [i32; 3]) -> Surroundings {
    let (rain, _) = game.native_weather();
    let sky = game.native_light(neighbour(pos, Side::Up)).1;
    Surroundings {
        water_sources: water_sources(game, pos),
        rain_on_top: rain > 0.5 && sky >= 15,
        in_nether: game
            .level
            .biome_at(&*game.host, pos)
            .is_some_and(|biome| NETHER_BIOMES.contains(&&*biome)),
    }
}

/// The lit state of the block (the `active` property), kept in step with the machine.
fn set_active(game: &mut Game, pos: [i32; 3], active: bool) {
    let shown = game.native_block_property(pos, "active").as_deref() == Some("true");
    if shown != active {
        game.native_set_block_property(pos, "active", if active { "true" } else { "false" });
    }
}

/// Moves the accumulator's water out to the neighbours on the sides that give fluid, 500 mB at most each.
/// The accumulator's offer is recomputed per side, so `output_taken` keeps the tank right.
fn auto_fluid_output(game: &mut Game, pos: [i32; 3], machine: &mut Accumulator) {
    for dir in Side::ALL {
        if !machine.gives_fluid(dir) {
            continue;
        }
        let Some(offer) = machine.output_offer() else {
            return;
        };
        let took = game.fill_fluid(
            neighbour(pos, dir),
            face(dir.opposite()),
            &offer.fluid_id,
            offer.amount_mb,
            true,
        );
        machine.output_taken(took);
    }
}

/// One server tick of the accumulator: its output first, then the water it makes.
fn tick_accumulator(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut machine = load_accumulator(&entity.nbt);
    auto_fluid_output(game, pos, &mut machine);
    if !machine.flags.redstone_control {
        machine.redstone = Default::default();
    }
    let powered = game.native_neighbor_signal(pos) > 0;
    let time_check = game.game_time() % 8 == 0;
    machine.tick(powered, time_check, surroundings(game, pos));
    entity.data = shown_accumulator(&machine);
    machine::set_tanks(&mut entity.nbt, &[&machine.tank]);
    machine::store(&mut entity.nbt, &machine);
    set_active(game, pos, machine.is_active());
}

/// Moves the finished items out of slots 2 and 3 to the neighbours on the sides that take them out.
fn auto_output(game: &mut Game, pos: [i32; 3], machine: &mut Insolator) {
    if !machine.flags.auto_output {
        return;
    }
    let mut left = machine.auto_transfer();
    for dir in Side::ALL {
        let near = neighbour(pos, dir);
        for slot in [2, 3] {
            if left == 0 {
                return;
            }
            if !machine.may_extract(dir, slot) {
                continue;
            }
            let Some(held) = machine.inventory.slots[slot].as_ref() else {
                continue;
            };
            let stack = Stack {
                item: held.item_id.clone(),
                count: held.count.min(left),
                damage: u32::from(held.damage),
                extra: held.extra.clone(),
            };
            let sent = stack.count;
            let rest = game
                .native_insert_item(near, face(dir.opposite()), stack)
                .map_or(0, |rest| rest.count);
            let moved = sent - rest;
            if moved == 0 {
                continue;
            }
            left -= moved;
            if let Some(held) = machine.inventory.slots[slot].as_mut() {
                held.count -= moved;
                if held.count == 0 {
                    machine.inventory.slots[slot] = None;
                }
            }
        }
    }
}

/// Pulls plants and fertilizer into slots 0 and 1 from the neighbours on the sides that insert them.
fn auto_input(game: &mut Game, pos: [i32; 3], machine: &mut Insolator) {
    if !machine.flags.auto_input {
        return;
    }
    let mut left = machine.auto_transfer();
    for dir in Side::ALL {
        let near = neighbour(pos, dir);
        let there = face(dir.opposite());
        let Some(views) = game.native_container_slots(near, there) else {
            continue;
        };
        for view in views {
            if left == 0 {
                return;
            }
            let Some(stack) = view.stack else {
                continue;
            };
            let Some(slot) = INSERT_SLOTS.into_iter().find(|&slot| {
                machine.may_insert(dir, slot) && machine.accepts_item(slot, &stack.item)
            }) else {
                continue;
            };
            let max = sides::stack_size(game, &stack.item);
            let held = machine.inventory.slots[slot].as_ref();
            if held.is_some_and(|held| held.item_id != stack.item || held.count >= max) {
                continue;
            }
            let have = held.map_or(0, |held| held.count);
            let want = stack.count.min(left).min(max - have);
            let taken = game.native_extract_item(near, there, view.slot, want);
            if taken == 0 {
                continue;
            }
            left -= taken;
            match machine.inventory.slots[slot].as_mut() {
                Some(held) => held.count += taken,
                None => {
                    machine.inventory.slots[slot] = Some(sides::held(
                        game,
                        &Stack {
                            count: taken,
                            ..stack.clone()
                        },
                    ));
                }
            }
        }
    }
}

/// One server tick of the insolator, as the fluid machines do it: the slots are copied in, the tick and
/// the auto transfers work on the copy, and only the changed slots are written back.
fn tick_insolator(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut machine = load_insolator(&entity.nbt);
    let before: Vec<Option<Held>> = entity
        .items
        .iter()
        .map(|item| item.as_ref().map(|item| sides::held_of(game, item)))
        .collect();
    machine.inventory.slots = before.clone();
    let plant = machine.inventory.slots[0]
        .as_ref()
        .map(|held| held.item_id.as_str());
    let fertilizer = machine.inventory.slots[1]
        .as_ref()
        .map(|held| held.item_id.as_str());
    let recipe = match (plant, fertilizer) {
        (Some(a), Some(b)) => insolator::recipe_for(a, b),
        _ => None,
    };
    if !machine.flags.redstone_control {
        machine.redstone = Default::default();
    }
    let powered = game.native_neighbor_signal(pos) > 0;
    let clock = game.game_time();
    let start_check = clock % 8 == 0;
    let seed = clock.unsigned_abs()
        ^ (u64::from(pos[0] as u32) << 40)
        ^ (u64::from(pos[1] as u32) << 20)
        ^ u64::from(pos[2] as u32);
    let mut rng = XorShift64::new(seed);
    let input = TickInput {
        powered,
        start_check,
        recipe: recipe.as_ref(),
    };
    let step = machine.tick(input, &mut rng);
    if step == Step::Finished || (step == Step::Idle && start_check) {
        auto_output(game, pos, &mut machine);
        auto_input(game, pos, &mut machine);
    }
    for (slot, (was, now)) in before.iter().zip(&machine.inventory.slots).enumerate() {
        if was == now {
            continue;
        }
        let Some(item) = entity.items.get_mut(slot) else {
            continue;
        };
        match now {
            None => *item = None,
            Some(held) => {
                if let Some(made) = sides::engine_stack(game, held) {
                    *item = Some(made);
                }
            }
        }
    }
    // The items live in the container only: nothing of them stays in the machine's state.
    for slot in machine.inventory.slots.iter_mut() {
        *slot = None;
    }
    set_active(game, pos, machine.is_active());
    entity.data = shown_insolator(&machine);
    machine::set_tanks(&mut entity.nbt, &[&machine.tank]);
    machine::store(&mut entity.nbt, &machine);
}

/// The RF the insolator takes in from any side. It never gives RF out.
struct Power {
    at: BlockSide,
}

impl RfReceiver for Power {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let energy = load_insolator(&other.nbt).energy;
                RfStore {
                    stored: energy.stored_rf,
                    capacity: energy.capacity_rf,
                    max_receive: energy.max_receive_rf,
                    max_extract: 0,
                }
            })
            .unwrap_or_default()
    }

    fn receive_rf(&self, host: &mut dyn ServerHost, rf: u64, simulate: bool) -> u64 {
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let mut machine = load_insolator(&other.nbt);
                let energy = &mut machine.energy;
                let take = rf
                    .min(energy.max_receive_rf)
                    .min(energy.capacity_rf.saturating_sub(energy.stored_rf));
                if !simulate && take > 0 {
                    energy.stored_rf += take;
                    machine::store(&mut other.nbt, &machine);
                }
                take
            })
            .unwrap_or(0)
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

thread_local! {
    /// Set while a wrapper asks the engine for the tank under it, so the wrapper is skipped.
    static ASKING_FLUIDS: Cell<bool> = const { Cell::new(false) };
    /// The same for the item container.
    static ASKING_ITEMS: Cell<bool> = const { Cell::new(false) };
}

/// The engine's tank of a grower, reached through its machine: a fill is water only, and only the
/// accumulator gives fluid out (the insolator's tank is used by its process alone).
struct Tanks {
    kind: Grower,
    at: BlockSide,
    own: Capability<dyn ResourceHandler<FluidResource>>,
}

impl Tanks {
    /// What the machine takes of `amount` mB of `id`.
    fn fill(&self, host: &mut dyn ServerHost, id: &str, amount: u32) -> u32 {
        let fluid = FluidStack::new(id.to_string(), amount);
        match self.kind {
            Grower::Accumulator => accumulator_at(host, self.at).fill(fluid, false),
            Grower::Insolator => insolator_at(host, self.at).fill(fluid, false),
        }
    }

    /// What the machine gives of `amount` mB.
    fn drain(&self, host: &mut dyn ServerHost, amount: u32) -> u32 {
        match self.kind {
            Grower::Accumulator => accumulator_at(host, self.at)
                .drain(amount, false)
                .map_or(0, |drained| drained.amount_mb),
            Grower::Insolator => 0,
        }
    }
}

/// The wrapper for the grower at `at`. The engine's own tank is asked under a flag, so this provider
/// answers nothing for that inner question.
fn provide_tanks(
    kind: Grower,
    host: &mut dyn ServerHost,
    at: BlockSide,
) -> Option<Box<dyn ResourceHandler<FluidResource>>> {
    if ASKING_FLUIDS.with(Cell::get) {
        return None;
    }
    ASKING_FLUIDS.with(|asking| asking.set(true));
    let own = at.level.capability(host, &FLUIDS, at.pos, at.side);
    ASKING_FLUIDS.with(|asking| asking.set(false));
    Some(Box::new(Tanks {
        kind,
        at,
        own: own?,
    }))
}

impl ResourceHandler<FluidResource> for Tanks {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, tank: usize) -> Option<FluidResource> {
        self.own.resource(host, tank)
    }

    fn amount(&self, host: &mut dyn ServerHost, tank: usize) -> u32 {
        self.own.amount(host, tank)
    }

    fn capacity(&self, host: &mut dyn ServerHost, tank: usize, fluid: &FluidResource) -> u32 {
        let water = fluid
            .fluid()
            .key()
            .is_some_and(|key| key.id(&*host) == WATER);
        if !water {
            return 0;
        }
        let real = match self.kind {
            Grower::Accumulator => accumulator_at(host, self.at).capacity_mb(),
            Grower::Insolator => insolator_at(host, self.at).tank.capacity_mb,
        };
        self.own.capacity(host, tank, fluid).min(real)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        tank: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let id = fluid
            .fluid()
            .key()
            .map_or_else(String::new, |key| key.id(&*host));
        let take = self.fill(host, &id, amount).min(amount);
        if take == 0 {
            return 0;
        }
        self.own.insert(host, tx, tank, fluid, take)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        tank: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let give = self.drain(host, amount);
        if give == 0 {
            return 0;
        }
        self.own.extract(host, tx, tank, fluid, give)
    }
}

/// The engine's item container of the insolator, reached through its side states: an insert goes in
/// where the rules take it, an extract comes out where they give it.
struct Items {
    at: BlockSide,
    own: Capability<dyn ResourceHandler<ItemResource>>,
}

/// The item wrapper for the insolator at `at`, as `provide_tanks` does for the tank.
fn provide_items(
    host: &mut dyn ServerHost,
    at: BlockSide,
) -> Option<Box<dyn ResourceHandler<ItemResource>>> {
    if ASKING_ITEMS.with(Cell::get) {
        return None;
    }
    ASKING_ITEMS.with(|asking| asking.set(true));
    let own = at.level.capability(host, &ITEMS, at.pos, at.side);
    ASKING_ITEMS.with(|asking| asking.set(false));
    Some(Box::new(Items { at, own: own? }))
}

impl Items {
    /// The insolator behind this side, and the side it is seen through.
    fn rules(&self, host: &mut dyn ServerHost) -> Option<(Insolator, Side)> {
        let face = self.at.side?;
        Some((insolator_at(host, self.at), side_of(face)))
    }

    fn shows(&self, host: &mut dyn ServerHost, slot: usize) -> bool {
        self.rules(host).is_some_and(|(machine, side)| {
            machine.may_insert(side, slot) || machine.may_extract(side, slot)
        })
    }

    fn gives(&self, host: &mut dyn ServerHost, slot: usize) -> bool {
        self.rules(host)
            .is_some_and(|(machine, side)| machine.may_extract(side, slot))
    }

    /// Whether the side takes `resource` into `slot`: the side's rule and the slot's input rule.
    fn takes(&self, host: &mut dyn ServerHost, slot: usize, resource: &ItemResource) -> bool {
        let Some((machine, side)) = self.rules(host) else {
            return false;
        };
        if !machine.may_insert(side, slot) {
            return false;
        }
        let game = Game::at(host, self.at.level);
        resource
            .to_stack(1)
            .is_some_and(|stack| machine.accepts_item(slot, &game.stack(&stack).item))
    }
}

impl ResourceHandler<ItemResource> for Items {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        if !self.shows(host, index) {
            return None;
        }
        self.own.resource(host, index)
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        if !self.shows(host, index) {
            return 0;
        }
        self.own.amount(host, index)
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        if !self.takes(host, index, resource) {
            return 0;
        }
        self.own.capacity(host, index, resource)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.takes(host, index, resource) {
            return 0;
        }
        self.own.insert(host, tx, index, resource, amount)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.gives(host, index) {
            return 0;
        }
        self.own.extract(host, tx, index, resource, amount)
    }
}

/// The menu: the insolator's lock button (`screens::grower_sheet` choices). The accumulator has none.
pub struct GrowerMenu(pub Grower);

#[mod_api::horizon_part]
impl MenuPart for GrowerMenu {
    /// Button 0 toggles the insolator's lock: slot 0 takes fertilizer only while it is on.
    fn menu_button_click(&self, _: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let id = event.context.id;
        let face = screens::side_face(id);
        let redstone = id == screens::REDSTONE_ID;
        let Some(other) = event.entity.as_deref_mut() else {
            return;
        };
        match self.0 {
            Grower::Accumulator => {
                let mut machine = load_accumulator(&other.nbt);
                match face {
                    Some(face) if machine.flags.reconfig_sides => {
                        machine.cycle_side(Side::ALL[face]);
                    }
                    None if redstone && machine.flags.redstone_control => {
                        machine.redstone = machine.redstone.next();
                    }
                    _ => return,
                }
                machine::store(&mut other.nbt, &machine);
            }
            Grower::Insolator => {
                let mut machine = load_insolator(&other.nbt);
                match face {
                    Some(face) if machine.flags.reconfig_sides => {
                        machine.cycle_side(Side::ALL[face]);
                    }
                    None if redstone && machine.flags.redstone_control => {
                        machine.redstone = machine.redstone.next();
                    }
                    None if id == 0 => machine.locked = !machine.locked,
                    _ => return,
                }
                machine::store(&mut other.nbt, &machine);
            }
        }
    }
}

/// One grower block.
pub struct GrowerBlock(pub Grower);

#[mod_api::horizon_part]
impl BlockPart for GrowerBlock {
    /// `ItemBlockMachine` placement: the placed grower takes the tier of its item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let kind = self.0;
        let tier = keeps::tier_of(stack);
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| match kind {
                Grower::Accumulator => machine::store(&mut entity.nbt, &Accumulator::new(tier)),
                Grower::Insolator => machine::store(&mut entity.nbt, &Insolator::new(tier)),
            });
        }
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    /// A bucket fills or empties the tank; any other item is left to the block's other rules.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if let Some(done) = super::tools::tool_click(host, event.click) {
            return Some(done);
        }
        super::fluid_machines::bucket_click(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let grower = self.0;
        if let Some(done) = machines::take_augment(host, event, |game, pos| {
            let removed = match grower {
                Grower::Accumulator => game.native_with_mod_block_entity(pos, |other| {
                    let mut machine = load_accumulator(&other.nbt);
                    let removed = machine.remove_last_augment();
                    machine::store(&mut other.nbt, &machine);
                    removed
                })??,
                Grower::Insolator => game.native_with_mod_block_entity(pos, |other| {
                    let mut machine = load_insolator(&other.nbt);
                    let removed = machine.remove_last_augment();
                    machine::store(&mut other.nbt, &machine);
                    removed
                })??,
            };
            let name = augment::machine_item(&removed)?.to_string();
            Some((name, augment::machine_drop(&removed).is_some()))
        }) {
            return Some(done);
        }
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        if Game::at(host, level)
            .with_player(event.click.player, None)
            .is_sneaking()
        {
            return None;
        }
        Game::at(host, level)
            .open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for GrowerBlock {
    /// The broken grower drops one item of its tier, and the augments it holds, one item each (the
    /// block's loot table is empty). The engine drops its slots' items itself.
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let (name, tier, augments) = match self.0 {
            Grower::Accumulator => {
                let machine = load_accumulator(&event.entity.nbt);
                ("accumulator", machine.tier(), machine.augments)
            }
            Grower::Insolator => {
                let machine = load_insolator(&event.entity.nbt);
                ("insolator", machine.tier(), machine.augments)
            }
        };
        if let Some(stack) = machines::machine_item(name, tier) {
            event.drops.push(stack);
        }
        for installed in &augments {
            if let Some(stack) = augment::machine_drop(installed).and_then(machines::drop_of) {
                event.drops.push(stack);
            }
        }
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        match self.0 {
            Grower::Accumulator => tick_accumulator(&mut game, event.pos, &mut entity),
            Grower::Insolator => tick_insolator(&mut game, event.pos, &mut entity),
        }
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(screens::grower_sheet(self.key())))
    }

    /// The engine gives a press on a block's own screen to the block, and the button to the menu.
    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if event.right {
            return None;
        }
        let key = match self.0 {
            Grower::Accumulator => Key::Accumulator,
            Grower::Insolator => Key::Insolator,
        };
        screens::grower_sheet(key)
            .choices
            .iter()
            .find(|choice| screens::inside(choice.rect, event.at))
            .map(|choice| choice.id)
            .or_else(|| screens::side_click(event.at))
            .or_else(|| screens::redstone_click(event.at))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(screens::grower_sheet(self.key()), event);
    }

    /// The insolator's outputs (slots 2 and 3) take nothing by hand.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        match self.0 {
            Grower::Accumulator => Some(false),
            Grower::Insolator => matches!(event.slot, 2 | 3).then_some(false),
        }
    }
}

impl GrowerBlock {
    fn key(&self) -> Key {
        match self.0 {
            Grower::Accumulator => Key::Accumulator,
            Grower::Insolator => Key::Insolator,
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in NAMES {
        machines::droppable(r, name);
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, GrowerBlock(kind)) {
            log::error!("thermal_rustpansion:{name}: {error:?}");
        }
        let block = r.block_key(&format!("thermal_rustpansion:{name}"));
        let menu = format!("thermal_rustpansion:{name}");
        let (slots, inputs, outputs) = match kind {
            Grower::Accumulator => (1, Vec::new(), Vec::new()),
            Grower::Insolator => (
                INSOLATOR_SLOTS,
                INSERT_SLOTS.to_vec(),
                EXTRACT_SLOTS.to_vec(),
            ),
        };
        let faces: Vec<usize> = if slots == 0 || kind == Grower::Accumulator {
            Vec::new()
        } else {
            (0..slots).collect()
        };
        r.block_container(
            &block,
            ModContainer {
                slots,
                menu: Some(menu.as_str().into()),
                inputs,
                outputs,
                faces: std::array::from_fn(|_| faces.clone()),
            },
        );
        r.menu_part(&menu, GrowerMenu(kind));
        let mb = match kind {
            // One block serves every tier: the engine's tank takes the largest, each machine caps its own.
            Grower::Accumulator => Accumulator::new(Tier::Resonant).capacity_mb(),
            Grower::Insolator => Insolator::new(Tier::Resonant).tank.capacity_mb,
        };
        let mut own = ModFluidTanks::default();
        own.tanks = vec![mb as i32];
        own.inputs = vec![0];
        own.outputs = vec![0];
        own.faces = std::array::from_fn(|_| vec![0]);
        r.block_fluids(&block, own);
        r.block_entity_capability_before_game(&FLUIDS, &entity, move |host, at| {
            provide_tanks(kind, host, at)
        });
        if kind == Grower::Insolator {
            r.block_entity_capability_before_game(&ITEMS, &entity, provide_items);
            r.block_entity_capability(&RF, &entity, |_, at| Some(Box::new(Power { at })));
        }
    }
}
