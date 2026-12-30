//! The cyclic assembler: its block entity keeps the rules' `Assembler` (RF, tank, side states, and the
//! slots' stacks only while ticking), the engine keeps the items, and the 3x3 schematic in slot 0 is
//! crafted in one step on the server tick. Its screen is `screens::ASSEMBLER_SHEET`.

use super::keeps;
use super::machines;
use super::screens;
use super::sides;
use mod_api::*;
use rekkit_core::energy::RfBuffer;
use rekkit_core::fluid::FluidStack;
use rekkit_core::inventory::ItemStack as Held;
use rekkit_hooks::rf::{RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, Stack, bridge, machine};
use serde::Deserialize;
use std::cell::Cell;
use thermal::assembler::{
    self, Assembler, GRID, Ingredient, Lookup, OUTPUT_SLOT, SCHEMATIC_SLOT, SLOT_COUNT, Schematic,
    TANK_MB,
};
use thermal::fluid_machine;
use thermal::machine::{EnergyConfig, Tier};

/// The custom data entry of a diagram schematic that holds the recipe, as JSON text.
const KEY: &str = "schematic";
/// The assembler's base power (`Machine.Assembler.BasePower`, default 20).
const BASE_POWER: u64 = 20;

#[derive(Deserialize)]
struct SavedCell {
    item: String,
    ore: Option<String>,
    fluid: Option<String>,
    #[serde(default)]
    mb: u32,
}

#[derive(Deserialize)]
struct SavedOutput {
    item: String,
    count: u32,
}

#[derive(Deserialize)]
struct Saved {
    cells: Vec<Option<SavedCell>>,
    output: SavedOutput,
}

/// `ns:id` with both parts present.
fn valid_id(id: &str) -> bool {
    id.split_once(':')
        .is_some_and(|(ns, name)| !ns.is_empty() && !name.is_empty())
}

fn ingredient(game: &Game, cell: SavedCell) -> Option<Ingredient> {
    if !valid_id(&cell.item) || cell.ore.as_deref().is_some_and(|ore| !valid_id(ore)) {
        return None;
    }
    let fluid = match cell.fluid {
        None => None,
        Some(id) if valid_id(&id) && cell.mb > 0 => Some(FluidStack::new(id, cell.mb)),
        Some(_) => return None,
    };
    let stack = Stack {
        item: cell.item.clone(),
        count: 1,
        damage: 0,
        extra: None,
    };
    Some(Ingredient {
        stack: sides::held(game, &stack),
        ore: cell.ore,
        fluid,
    })
}

/// The schematic in `item` (its custom data `schematic`) and the output it names. None when the
/// item holds no schematic, or the text is malformed in any way: then nothing is crafted.
pub fn read(game: &Game, item: &ItemStack) -> Option<(Schematic, Held)> {
    let text = bridge::custom_data_text(game.stack(item).extra.as_deref()).remove(KEY)?;
    let saved: Saved = ::serde_json::from_str(&text).ok()?;
    if !valid_id(&saved.output.item) || saved.output.count == 0 {
        return None;
    }
    let cells = saved
        .cells
        .into_iter()
        .map(|cell| match cell {
            None => Some(None),
            Some(cell) => ingredient(game, cell).map(Some),
        })
        .collect::<Option<Vec<Option<Ingredient>>>>()?;
    let cells: [Option<Ingredient>; GRID] = cells.try_into().ok()?;
    let output = Stack {
        item: saved.output.item,
        count: saved.output.count,
        damage: 0,
        extra: None,
    };
    Some((Schematic { cells }, sides::held(game, &output)))
}

/// What the engine knows about items, for the rules.
struct Rules<'g, 'a>(&'g Game<'a>);

impl Lookup for Rules<'_, '_> {
    fn has_ore(&self, stack: &Held, ore: &str) -> bool {
        sides::tagged(self.0, &stack.item_id, ore)
    }

    fn container(&self, stack: &Held) -> Option<Held> {
        let item = self.0.engine(&bridge::engine_stack(stack))?;
        let left = self.0.host.item_crafting_remainder(&item)?;
        Some(sides::held_of(self.0, &left))
    }
}

/// A new assembler of `tier`, as the block entity holds none yet.
fn fresh(tier: Tier) -> Assembler {
    let config = EnergyConfig::new(BASE_POWER, tier);
    let transfer = config.max_power * thermal::machine::transfer_factor(tier);
    let mut assembler = Assembler::new(RfBuffer::new(config.max_energy, transfer, transfer));
    assembler.tier = tier;
    assembler
}

/// The assembler in a block entity; its tank is the engine's `FLUIDS` entry, which `tick` writes.
fn load(nbt: &Compound) -> Assembler {
    let mut assembler = machine::load::<Assembler>(nbt).unwrap_or_else(|| fresh(Tier::Basic));
    assembler.tank = machine::tank(nbt, 0, TANK_MB);
    assembler
}

thread_local! {
    /// Set while the wrapper asks the engine for the tank under it, so the wrapper is skipped.
    static ASKING_TANK: Cell<bool> = const { Cell::new(false) };
}

/// The engine's tank of the assembler, reached through its side state: a fill or drain goes
/// through the engine's own tank, where the side state opens it (a bucket click is not gated).
struct Tank {
    at: BlockSide,
    own: Capability<dyn ResourceHandler<FluidResource>>,
}

fn provide_tank(
    host: &mut dyn ServerHost,
    at: BlockSide,
) -> Option<Box<dyn ResourceHandler<FluidResource>>> {
    if ASKING_TANK.with(Cell::get) {
        return None;
    }
    ASKING_TANK.with(|asking| asking.set(true));
    let own = at.level.capability(host, &FLUIDS, at.pos, at.side);
    ASKING_TANK.with(|asking| asking.set(false));
    Some(Box::new(Tank { at, own: own? }))
}

/// The side state of the face a wrapper sits on, as the block entity holds it. A capability with no
/// face (a bucket click) is not gated: it gets the state that opens everything.
fn face_state(host: &mut dyn ServerHost, at: BlockSide) -> usize {
    let Some(face) = at.side else {
        return OPEN_ALL;
    };
    Game::at(host, at.level)
        .native_with_mod_block_entity(at.pos, |other| {
            load(&other.nbt).sides[sides::side_of(face) as usize]
        })
        .unwrap_or(0)
}

impl Tank {
    fn opens(&self, host: &mut dyn ServerHost, open: fn(usize) -> bool) -> bool {
        open(face_state(host, self.at))
    }
}

/// The face-state that opens every slot and tank (`Machine.Assembler` state 5).
const OPEN_ALL: usize = 5;

/// The engine's container of the assembler, reached through its side states, as `sides::provide`
/// does for the item machines: an insert or extract goes through the engine's own container where
/// the side state and the slot rules allow it.
struct Items {
    at: BlockSide,
    own: Capability<dyn ResourceHandler<ItemResource>>,
}

thread_local! {
    /// Set while the item wrapper asks the engine for the container under it.
    static ASKING_ITEMS: Cell<bool> = const { Cell::new(false) };
}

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
    /// Whether `item` (of `resource`) may go into `slot` from the wrapper's side.
    fn takes(&self, host: &mut dyn ServerHost, slot: usize, resource: &ItemResource) -> bool {
        let state = face_state(host, self.at);
        let game = Game::at(host, self.at.level);
        resource
            .to_stack(1)
            .is_some_and(|stack| assembler::may_insert_item(state, slot, &game.stack(&stack).item))
    }
}

impl ResourceHandler<ItemResource> for Items {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, slot: usize) -> Option<ItemResource> {
        let state = face_state(host, self.at);
        if !(assembler::may_insert(state, slot) || assembler::may_extract(state, slot)) {
            return None;
        }
        self.own.resource(host, slot)
    }

    fn amount(&self, host: &mut dyn ServerHost, slot: usize) -> u32 {
        let state = face_state(host, self.at);
        if !(assembler::may_insert(state, slot) || assembler::may_extract(state, slot)) {
            return 0;
        }
        self.own.amount(host, slot)
    }

    fn capacity(&self, host: &mut dyn ServerHost, slot: usize, resource: &ItemResource) -> u32 {
        if !self.takes(host, slot, resource) {
            return 0;
        }
        self.own.capacity(host, slot, resource)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        slot: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.takes(host, slot, resource) {
            return 0;
        }
        self.own.insert(host, tx, slot, resource, amount)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        slot: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !assembler::may_extract(face_state(host, self.at), slot) {
            return 0;
        }
        self.own.extract(host, tx, slot, resource, amount)
    }
}

impl ResourceHandler<FluidResource> for Tank {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, tank: usize) -> Option<FluidResource> {
        if !self.opens(host, |state| {
            assembler::allows_insert(state) || assembler::allows_extract(state)
        }) {
            return None;
        }
        self.own.resource(host, tank)
    }

    fn amount(&self, host: &mut dyn ServerHost, tank: usize) -> u32 {
        if !self.opens(host, |state| {
            assembler::allows_insert(state) || assembler::allows_extract(state)
        }) {
            return 0;
        }
        self.own.amount(host, tank)
    }

    fn capacity(&self, host: &mut dyn ServerHost, tank: usize, fluid: &FluidResource) -> u32 {
        if !self.opens(host, assembler::allows_insert) {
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
        if tank != 0 || !self.opens(host, assembler::allows_insert) {
            return 0;
        }
        self.own.insert(host, tx, tank, fluid, amount)
    }

    fn extract(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        tank: usize,
        fluid: &FluidResource,
        amount: u32,
    ) -> u32 {
        if tank != 0 || !self.opens(host, assembler::allows_extract) {
            return 0;
        }
        self.own.extract(host, tx, tank, fluid, amount)
    }
}

/// The data the screen draws: energy in pixels of 48, then the tank's fluid code and its height.
fn shown(assembler: &Assembler) -> Vec<i32> {
    let energy = &assembler.energy;
    let energy_px = match energy.capacity_rf {
        0 => 0,
        capacity => energy.stored_rf * 48 / capacity,
    };
    let tank = &assembler.tank;
    let code = tank.fluid_id().map_or(0, fluid_machine::fluid_code);
    let px = match tank.capacity_mb {
        0 => 0,
        capacity => tank.amount_mb() * 47 / capacity,
    };
    vec![energy_px as i32, code, px as i32]
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut assembler = load(&entity.nbt);
    let powered = game.native_neighbor_signal(pos) > 0;
    let before: Vec<Option<Held>> = entity
        .items
        .iter()
        .map(|item| item.as_ref().map(|item| sides::held_of(game, item)))
        .collect();
    assembler.inventory.slots = before.clone();

    let schematic = entity
        .items
        .get(SCHEMATIC_SLOT)
        .and_then(|item| item.as_ref())
        .and_then(|item| read(game, item));
    if let Some((schematic, output)) = schematic {
        let runs = assembler.redstone.allows(powered);
        let craft = assembler.plan(&schematic, Some(&output), &Rules(game), runs);
        if let Some(craft) = craft {
            let grid: [Option<Stack>; GRID] = craft
                .grid
                .each_ref()
                .map(|cell| cell.as_ref().map(bridge::engine_stack));
            let result = game.craft(&grid).map(|(made, _)| sides::held(game, &made));
            assembler.commit(craft, result);
        }
    }

    for (slot, (was, now)) in before.iter().zip(&assembler.inventory.slots).enumerate() {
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
    for slot in assembler.inventory.slots.iter_mut() {
        *slot = None;
    }
    entity.data = shown(&assembler);
    machine::set_tanks(&mut entity.nbt, &[&assembler.tank]);
    machine::store(&mut entity.nbt, &assembler);
}

/// The RF the assembler takes in from any side. It never gives RF out.
struct Power {
    at: BlockSide,
}

impl RfReceiver for Power {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        Game::at(host, self.at.level)
            .native_with_mod_block_entity(self.at.pos, |other| {
                let energy = load(&other.nbt).energy;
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
                let mut assembler = load(&other.nbt);
                let energy = &mut assembler.energy;
                let take = rf
                    .min(energy.max_receive_rf)
                    .min(energy.capacity_rf.saturating_sub(energy.stored_rf));
                if !simulate && take > 0 {
                    energy.stored_rf += take;
                    machine::store(&mut other.nbt, &assembler);
                }
                take
            })
            .unwrap_or(0)
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

pub struct AssemblerBlock;

#[mod_api::horizon_part]
impl BlockPart for AssemblerBlock {
    /// `ItemBlockMachine` placement: the placed assembler takes the tier of its item.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(stack) = event.stack else {
            return;
        };
        let tier = keeps::tier_of(stack);
        if let Some(mut game) = Game::new(host) {
            game.native_with_mod_block_entity(event.pos, |entity| {
                machine::store(&mut entity.nbt, &fresh(tier));
            });
        }
    }

    /// The front of the block faces the placer, as the machines do.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = machines::facing_toward(event.context.yaw);
        Some(event.state.with(&states, "facing", facing).ok())
    }

    /// A bucket fills or empties the tank, unless the player is sneaking (as the fluid machines do).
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

    /// The menu opens on a click, unless the player is sneaking (as the machines do).
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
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
impl BlockEntityPart for AssemblerBlock {
    /// The broken assembler drops one item of its tier (the block's loot table is empty).
    fn pre_remove_side_effects(
        &self,
        host: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        if host.is_client_side() {
            return;
        }
        if let Some(stack) = machines::machine_item("assembler", load(&event.entity.nbt).tier) {
            event.drops.push(stack);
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
        tick(&mut game, event.pos, &mut entity);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(screens::screen(screens::assembler_sheet()))
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screens::draw(screens::assembler_sheet(), event);
    }

    /// The output slot is take-only.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        (event.slot as usize == OUTPUT_SLOT).then_some(false)
    }
}

pub fn register(r: &mut dyn Registrar) {
    machines::droppable(r, "assembler");
    let entity = r
        .block_entity_type("assembler")
        .blocks(&["assembler"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, AssemblerBlock) {
        log::error!("thermal_rustpansion:assembler: {error:?}");
    }
    let block = r.block_key("thermal_rustpansion:assembler");
    // Every slot on every face: the side states change, so `Items` gates them, and it needs the engine's
    // slot numbers under it to be the assembler's own.
    let inserts: Vec<usize> = (0..SLOT_COUNT)
        .filter(|&slot| assembler::may_insert(5, slot))
        .collect();
    let extracts: Vec<usize> = (0..SLOT_COUNT)
        .filter(|&slot| assembler::may_extract(5, slot))
        .collect();
    let faces: [Vec<usize>; 6] = std::array::from_fn(|_| (0..SLOT_COUNT).collect());
    r.block_container(
        &block,
        ModContainer {
            slots: SLOT_COUNT,
            menu: Some("thermal_rustpansion:slots_21".into()),
            inputs: inserts,
            outputs: extracts,
            faces,
        },
    );
    let mut own = ModFluidTanks::default();
    own.tanks = vec![TANK_MB as i32];
    own.inputs = vec![0];
    own.outputs = vec![0];
    own.faces = std::array::from_fn(|_| vec![0]);
    r.block_fluids(&block, own);
    r.block_entity_capability_before_game(&FLUIDS, &entity, |host, at| provide_tank(host, at));
    r.block_entity_capability_before_game(&ITEMS, &entity, |host, at| provide_items(host, at));
    r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(Power { at })));
}
