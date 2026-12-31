//! The five fluid machines (crucible, transposer, precipitator, extruder, charger): each keeps its
//! `FluidMachine` in the block entity, its tanks in the engine's fluid storage, ticks on the server
//! and takes RF from any side. Fluid and items move only through the side states the rules open;
//! a bucket clicked on the block fills or empties the tank; a choice button sets the product or mode.

use super::keeps;
use super::machines;
use super::screens;
use super::sides;
use mod_api::fluid_util::{first_stack_contained, interact_with_fluid_handler};
use mod_api::*;
use rekkit_core::fluid::{FluidStack, FluidTank};
use rekkit_core::inventory::ItemStack as Held;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::game::face;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, Stack, bridge, machine};
use std::cell::Cell;
use std::collections::HashMap;
use thermal::carried;
use thermal::fluid_machine::{self, FluidKind, FluidMachine};
use thermal::machine::{Step, Tier};

/// The fluid machine blocks, by name, and their kind.
const KINDS: [(&str, FluidKind); 5] = [
    ("crucible", FluidKind::Crucible),
    ("transposer", FluidKind::Transposer),
    ("precipitator", FluidKind::Precipitator),
    ("extruder", FluidKind::Extruder),
    ("charger", FluidKind::Charger),
];

/// One fluid machine block, of one kind.
pub struct FluidBlock(pub FluidKind);

/// The machine's menu: `thermal_rustpansion:fluid_<name>`, declared in `data/thermal_rustpansion/horizon/menu`.
fn menu(kind: FluidKind) -> &'static str {
    match kind {
        FluidKind::Crucible => "thermal_rustpansion:fluid_crucible",
        FluidKind::Transposer => "thermal_rustpansion:fluid_transposer",
        FluidKind::Precipitator => "thermal_rustpansion:fluid_precipitator",
        FluidKind::Extruder => "thermal_rustpansion:fluid_extruder",
        FluidKind::Charger => "thermal_rustpansion:fluid_charger",
    }
}

/// The front of the block faces the placer (the same yaw rule as machines.rs).
fn facing_toward(yaw: f32) -> &'static str {
    match (yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3 {
        0 => "north",
        1 => "east",
        2 => "south",
        _ => "west",
    }
}

/// The slot finished items wait in. The crucible has none: its output is fluid.
fn output_slot(kind: FluidKind) -> Option<usize> {
    match kind {
        FluidKind::Crucible => None,
        FluidKind::Transposer | FluidKind::Charger => Some(2),
        FluidKind::Precipitator | FluidKind::Extruder => Some(0),
    }
}

/// Whether a player may not put something into `slot` by hand: the output and the working slot.
fn refuses(kind: FluidKind, slot: usize) -> bool {
    output_slot(kind) == Some(slot)
        || (slot == 1
            && matches!(
                kind,
                FluidKind::Transposer | FluidKind::Charger | FluidKind::Extruder
            ))
}

/// The machine in a block entity, its tanks as the engine keeps them; a new one where none is saved.
fn load(kind: FluidKind, nbt: &Compound) -> FluidMachine {
    let mut machine =
        machine::load::<FluidMachine>(nbt).unwrap_or_else(|| FluidMachine::new(kind, Tier::Basic));
    let spec = machine.spec();
    for (i, tank) in machine.tanks.iter_mut().enumerate() {
        *tank = machine::tank(nbt, i, spec.tanks_mb[i]);
    }
    machine
}

/// The fluid machine at `at`, as its block entity holds it; a new one where there is none.
fn machine_at(host: &mut dyn ServerHost, kind: FluidKind, at: BlockSide) -> FluidMachine {
    Game::at(host, at.level)
        .native_with_mod_block_entity(at.pos, |other| load(kind, &other.nbt))
        .unwrap_or_else(|| FluidMachine::new(kind, Tier::Basic))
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

/// The numbers the screens draw: energy in pixels of 48, progress of 24, then per tank its fluid's
/// code and height in pixels of 47, then the selection and the Transposer's mode.
fn shown(machine: &FluidMachine) -> Vec<i32> {
    let energy = &machine.energy;
    let energy_px = super::screens::px(
        energy.stored_rf,
        energy.capacity_rf,
        super::screens::ENERGY_PX,
    );
    let mut data = vec![energy_px, machine.progress_scaled(24) as i32];
    for index in 0..2 {
        let (code, px) = match machine.tanks.get(index) {
            Some(tank) => {
                let code = tank.fluid_id().map_or(0, fluid_machine::fluid_code);
                let px = super::screens::px(
                    u64::from(tank.amount_mb()),
                    u64::from(tank.capacity_mb),
                    super::screens::TANK_PX,
                );
                (code, px)
            }
            None => (0, 0),
        };
        data.extend([code, px]);
    }
    data.extend([i32::from(machine.selection()), i32::from(machine.reverse())]);
    let mut data = super::screens::with_sides(data, machine.sides, machine.flags.reconfig_sides);
    data.push(super::screens::redstone_data(
        machine.flags.redstone_control,
        machine.redstone,
    ));
    data
}

/// Moves the finished items out of the output slot to the neighbours on the sides that take them out.
fn auto_output(game: &mut Game, pos: [i32; 3], machine: &mut FluidMachine) {
    let Some(slot) = output_slot(machine.kind()) else {
        return;
    };
    if !machine.flags.auto_output {
        return;
    }
    for dir in Side::ALL {
        if !machine.may_extract(dir, slot) {
            continue;
        }
        let Some(held) = machine.inventory.slots[slot].as_ref() else {
            return;
        };
        let stack = Stack {
            item: held.item_id.clone(),
            count: held.count,
            damage: u32::from(held.damage),
            extra: held.extra.clone(),
        };
        let sent = stack.count;
        let near = neighbour(pos, dir);
        let rest = game
            .native_insert_item(near, face(dir.opposite()), stack)
            .map_or(0, |rest| rest.count);
        let moved = sent - rest;
        if moved == 0 {
            continue;
        }
        if let Some(held) = machine.inventory.slots[slot].as_mut() {
            held.count -= moved;
            if held.count == 0 {
                machine.inventory.slots[slot] = None;
            }
        }
    }
}

/// Pulls ingredients into slot 0 from the neighbours on the sides that insert into it, up to the
/// tier's transfer, and only what the machine's rules take.
fn auto_input(game: &mut Game, pos: [i32; 3], machine: &mut FluidMachine) {
    if !machine.flags.auto_input {
        return;
    }
    let mut left = machine.auto_transfer();
    for dir in Side::ALL {
        if left == 0 {
            return;
        }
        if !machine.may_insert(dir, 0) {
            continue;
        }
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
            if !machine.accepts_item(0, &stack.item) {
                continue;
            }
            let max = sides::stack_size(game, &stack.item);
            let held = machine.inventory.slots[0].as_ref();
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
            match machine.inventory.slots[0].as_mut() {
                Some(held) => held.count += taken,
                None => {
                    machine.inventory.slots[0] = Some(sides::held(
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

/// The tank's fluid to the neighbours on the sides that give fluid, up to 500 mB a side.
fn auto_fluid_output(game: &mut Game, pos: [i32; 3], machine: &mut FluidMachine) {
    if !machine.flags.auto_output {
        return;
    }
    for dir in Side::ALL {
        if !machine.gives_fluid(dir) {
            continue;
        }
        let Some(stack) = machine.tanks[0].drain(500, false) else {
            return;
        };
        let took = game.fill_fluid(
            neighbour(pos, dir),
            face(dir.opposite()),
            &stack.fluid_id,
            stack.amount_mb,
            true,
        );
        machine.tanks[0].drain(took, true);
    }
}

/// The custom data key a florb keeps its fluid under (carried.rs reads it).
const FLORB_FLUID: &str = "thermal_rustpansion:fluid";

/// The `extra` of a florb filled from the tank, when a florb is waiting for it.
fn florb_extra(game: &Game, machine: &FluidMachine) -> Option<String> {
    let mut waits = machine.inventory.slots.iter().take(2).flatten();
    if !waits.any(|item| carried::is_florb(&item.item_id)) {
        return None;
    }
    let fluid = machine.tanks[0].fluid_id()?;
    let mut stack = game.engine(&Stack {
        item: carried::florb_of(carried::temperature_of(fluid)).into(),
        count: 1,
        damage: 0,
        extra: None,
    })?;
    let data = HashMap::from([(FLORB_FLUID.into(), fluid.into())]);
    bridge::set_custom_data(&mut stack, &data, None);
    game.stack(&stack).extra
}

/// One server tick of a fluid machine. Its slots are the engine's container: they are copied in,
/// the tick and the auto transfers work on the copy, and only the changed ones are written back.
fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: FluidKind) {
    let mut machine = load(kind, &entity.nbt);
    let before: Vec<Option<Held>> = entity
        .items
        .iter()
        .map(|item| item.as_ref().map(|item| sides::held_of(game, item)))
        .collect();
    machine.inventory.slots = before.clone();
    auto_fluid_output(game, pos, &mut machine);
    let powered = game.native_neighbor_signal(pos) > 0;
    let start_check = game.game_time() % 8 == 0;
    if kind == FluidKind::Transposer {
        machine.florb_extra = florb_extra(game, &machine);
    }
    let step = machine.tick(powered, start_check);
    if kind == FluidKind::Charger {
        super::tools::charge_working(game, &mut machine);
    }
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
    let active = machine.is_active();
    let shown_active = game.native_block_property(pos, "active").as_deref() == Some("true");
    if shown_active != active {
        game.native_set_block_property(pos, "active", if active { "true" } else { "false" });
    }
    entity.data = shown(&machine);
    let tanks: Vec<&FluidTank> = machine.tanks.iter().collect();
    machine::set_tanks(&mut entity.nbt, &tanks);
    machine::store(&mut entity.nbt, &machine);
}

/// The RF a fluid machine takes in from any side. Machines never give RF out.
struct Power {
    kind: FluidKind,
    at: BlockSide,
}

impl RfReceiver for Power {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let kind = self.kind;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let energy = load(kind, &other.nbt).energy;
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
        let kind = self.kind;
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let mut machine = load(kind, &other.nbt);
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
    /// Set while a wrapper asks the engine for the tanks under it, so the wrapper is skipped.
    static ASKING_GAME: Cell<bool> = const { Cell::new(false) };
    /// The same for the item container.
    static ASKING_ITEMS: Cell<bool> = const { Cell::new(false) };
}

/// The engine's tanks of a machine, reached through its side states: a fill or drain goes through
/// the engine's own tanks, so its transactions apply, and only where the rules open it.
struct Tanks {
    kind: FluidKind,
    at: BlockSide,
    own: Capability<dyn ResourceHandler<FluidResource>>,
}

/// The wrapper for the machine at `at`. The engine's own tanks are asked under a flag, so this
/// provider answers nothing for that inner question.
fn provide(
    kind: FluidKind,
    host: &mut dyn ServerHost,
    at: BlockSide,
) -> Option<Box<dyn ResourceHandler<FluidResource>>> {
    if ASKING_GAME.with(Cell::get) {
        return None;
    }
    ASKING_GAME.with(|asking| asking.set(true));
    let own = at.level.capability(host, &FLUIDS, at.pos, at.side);
    ASKING_GAME.with(|asking| asking.set(false));
    Some(Box::new(Tanks {
        kind,
        at,
        own: own?,
    }))
}

/// The engine's container of a machine, reached through its side states: an insert or extract
/// goes through the engine's own handler, where the side state and the input rules allow it.
struct Items {
    kind: FluidKind,
    at: BlockSide,
    own: Capability<dyn ResourceHandler<ItemResource>>,
}

/// The item wrapper for the machine at `at`, as `provide` does for the tanks.
fn provide_items(
    kind: FluidKind,
    host: &mut dyn ServerHost,
    at: BlockSide,
) -> Option<Box<dyn ResourceHandler<ItemResource>>> {
    if ASKING_ITEMS.with(Cell::get) {
        return None;
    }
    ASKING_ITEMS.with(|asking| asking.set(true));
    let own = at.level.capability(host, &ITEMS, at.pos, at.side);
    ASKING_ITEMS.with(|asking| asking.set(false));
    Some(Box::new(Items {
        kind,
        at,
        own: own?,
    }))
}

impl Items {
    /// The side the wrapper sits on, with the machine behind it.
    fn rules(&self, host: &mut dyn ServerHost) -> Option<(FluidMachine, Side)> {
        let face = self.at.side?;
        Some((machine_at(host, self.kind, self.at), side_of(face)))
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

    /// Whether the side takes `resource` into `slot`: the side's rule and the slot's recipe.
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

/// A click with a bucket fills or empties the block's tank; None for a sneaking player and for any other item.
pub fn bucket_click(
    host: &mut dyn ServerHost,
    event: &UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    let (click, held) = (event.click, event.click.stack?);
    if click.hand != Hand::Main {
        return None;
    }
    let sneaking = Game::new(host)?
        .with_player(click.player, Some(held))
        .is_sneaking();
    if sneaking {
        return None;
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    first_stack_contained(host, &hand)?;
    let player = host.player(click.player)?;
    let level = player.level(host)?;
    let done = interact_with_fluid_handler(host, player, click.hand, level, click.pos, None);
    done.then(|| Game::new(host)?.with_player(click.player, None).answer())?
}

/// The side a fluid move goes through: the one it came by, or for a bucket click the first side
/// the rules open for it.
fn gate(machine: &FluidMachine, side: Option<mod_api::Direction>, fill: bool) -> Option<Side> {
    match side {
        Some(dir) => Some(side_of(dir)),
        None => Side::ALL.into_iter().find(|&dir| {
            if fill {
                machine.takes_fluid(dir)
            } else {
                machine.gives_fluid(dir)
            }
        }),
    }
}

/// Whether the rules put `fluid` into tank `tank` from `side`.
fn routes(machine: &FluidMachine, side: Side, fluid: &str, tank: usize) -> bool {
    machine.tank_for(fluid) == Some(tank) && machine.takes_fluid(side)
}

impl Tanks {
    fn machine(&self, host: &mut dyn ServerHost) -> FluidMachine {
        machine_at(host, self.kind, self.at)
    }
}

impl ResourceHandler<FluidResource> for Tanks {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, tank: usize) -> Option<FluidResource> {
        let machine = self.machine(host);
        gate(&machine, self.at.side, false)?;
        self.own.resource(host, tank)
    }

    fn amount(&self, host: &mut dyn ServerHost, tank: usize) -> u32 {
        let machine = self.machine(host);
        if gate(&machine, self.at.side, false).is_none() {
            return 0;
        }
        self.own.amount(host, tank)
    }

    fn capacity(&self, host: &mut dyn ServerHost, tank: usize, fluid: &FluidResource) -> u32 {
        let machine = self.machine(host);
        let id = fluid
            .fluid()
            .key()
            .map_or_else(String::new, |key| key.id(&*host));
        let Some(side) = gate(&machine, self.at.side, true) else {
            return 0;
        };
        if !routes(&machine, side, &id, tank) {
            return 0;
        }
        self.own.capacity(host, tank, fluid)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        tank: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        let mut machine = self.machine(host);
        let id = fluid
            .fluid()
            .key()
            .map_or_else(String::new, |key| key.id(&*host));
        let Some(side) = gate(&machine, self.at.side, true) else {
            return 0;
        };
        if !routes(&machine, side, &id, tank) {
            return 0;
        }
        let take = machine
            .fill(side, FluidStack::new(id, amount), false)
            .min(amount);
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
        let mut machine = self.machine(host);
        let Some(side) = gate(&machine, self.at.side, false) else {
            return 0;
        };
        // The rules drain only tank 0.
        if tank != 0 {
            return 0;
        }
        let give = machine
            .drain(side, amount, false)
            .map_or(0, |drained| drained.amount_mb);
        if give == 0 {
            return 0;
        }
        self.own.extract(host, tx, tank, fluid, give)
    }
}

/// A fluid machine's menu: the choice buttons, which the screen draws and the server reads.
pub struct FluidMenu(pub FluidKind);

#[mod_api::horizon_part]
impl MenuPart for FluidMenu {
    /// Button `id` sets the Precipitator's or Extruder's product, toggles the Transposer's mode, or
    /// cycles a side or the redstone mode when the augment for it is in.
    fn menu_button_click(&self, _: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let kind = self.0;
        let id = event.context.id;
        let Some(other) = event.entity.as_deref_mut() else {
            return;
        };
        let mut machine = load(kind, &other.nbt);
        let changed = if let Some(face) = screens::side_face(id) {
            let reconfig = machine.flags.reconfig_sides;
            if reconfig {
                machine.cycle_side(Side::ALL[face]);
            }
            reconfig
        } else if id == screens::REDSTONE_ID {
            let control = machine.flags.redstone_control;
            if control {
                machine.redstone = machine.redstone.next();
            }
            control
        } else {
            match kind {
                FluidKind::Transposer => id == 0 && machine.set_reverse(!machine.reverse()),
                FluidKind::Precipitator | FluidKind::Extruder => {
                    (0..=2).contains(&id) && machine.set_selection(id as u8)
                }
                _ => false,
            }
        };
        if changed {
            machine::store(&mut other.nbt, &machine);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for FluidBlock {
    /// `ItemBlockMachine` placement: the placed machine takes the tier of its item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let kind = self.0;
        let tier = keeps::tier_of(stack);
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                machine::store(&mut entity.nbt, &FluidMachine::new(kind, tier));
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
        let kind = self.0;
        if let Some(result) = machines::use_augment(host, event, |game, pos, name| {
            let mut machine = game
                .native_with_mod_block_entity(pos, |other| load(kind, &other.nbt))
                .unwrap_or_else(|| FluidMachine::new(kind, Tier::Basic));
            machine.install_augment(name)?;
            game.native_with_mod_block_entity(pos, |other| {
                machine::store(&mut other.nbt, &machine)
            });
            Ok(())
        }) {
            return Some(result);
        }
        bucket_click(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let kind = self.0;
        if let Some(done) = machines::take_augment(host, event, |game, pos| {
            let mut machine = game
                .native_with_mod_block_entity(pos, |other| load(kind, &other.nbt))
                .unwrap_or_else(|| FluidMachine::new(kind, Tier::Basic));
            let name = machine.remove_last_augment()?;
            let give = !fluid_machine::is_default(&name);
            game.native_with_mod_block_entity(pos, |other| {
                machine::store(&mut other.nbt, &machine)
            });
            Some((name, give))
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
impl BlockEntityPart for FluidBlock {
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
        tick(&mut game, event.pos, &mut entity, self.0);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    /// The broken machine drops one item of its tier, and the augments it holds, one item each.
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        let machine = load(self.0, &event.entity.nbt);
        if let Some((name, _)) = KINDS.iter().find(|(_, kind)| *kind == self.0)
            && let Some(stack) = machines::machine_item(name, machine.tier())
        {
            event.drops.push(stack);
        }
        for installed in machine
            .installed
            .iter()
            .filter(|name| !fluid_machine::is_default(name))
        {
            if let Some(stack) = machines::drop_of(installed) {
                event.drops.push(stack);
            }
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(screens::fluid_sheet(self.0)))
    }

    /// The engine gives a press on a block's own screen to the block, and the button to the menu.
    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if event.right {
            return None;
        }
        screens::fluid_sheet(self.0)
            .choices
            .iter()
            .find(|choice| screens::inside(choice.rect, event.at))
            .map(|choice| choice.id)
            .or_else(|| screens::side_click(event.at))
            .or_else(|| screens::redstone_click(event.at))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(screens::fluid_sheet(self.0), event);
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        refuses(self.0, event.slot as usize).then_some(false)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for level in 1..=3 {
        machines::droppable(r, &format!("augment_machine_extruder_boost_{level}"));
    }
    for (name, kind) in KINDS {
        machines::droppable(r, name);
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, FluidBlock(kind)) {
            log::error!("thermal_rustpansion:{name}: {error:?}");
        }
        let block = r.block_key(&format!("thermal_rustpansion:{name}"));
        let spec = kind.spec();
        let all: Vec<usize> = (0..spec.tanks_mb.len()).collect();
        r.block_container(
            &block,
            ModContainer {
                slots: spec.slot_count,
                menu: Some(menu(kind).into()),
                inputs: spec.insert_slots.to_vec(),
                outputs: spec.extract_slots.to_vec(),
                // Every slot, so the slot numbers `Items` gates are the machine's own.
                faces: std::array::from_fn(|_| (0..spec.slot_count).collect()),
            },
        );
        r.menu_part(menu(kind), FluidMenu(kind));
        if !all.is_empty() {
            let mut own = ModFluidTanks::default();
            own.tanks = spec.tanks_mb.iter().map(|&mb| mb as i32).collect();
            own.inputs = all.clone();
            own.outputs = all.clone();
            own.faces = std::array::from_fn(|_| all.clone());
            r.block_fluids(&block, own);
            r.block_entity_capability_before_game(&FLUIDS, &entity, move |host, at| {
                provide(kind, host, at)
            });
        }
        r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
            provide_items(kind, host, at)
        });
        r.block_entity_capability(&RF, &entity, move |_, at| {
            Some(Box::new(Power { kind, at }))
        });
    }
}
