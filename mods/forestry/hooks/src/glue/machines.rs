//! The factory machines on the engine: the slots and tanks are the engine's, the rules `fo::machines`'.

use super::power::{ENERGY, Store, energy};
use super::{
    circuits, engine_stack, facing_toward, held, items as containers, screens, stack_size,
};
use fo::circuits::Socket;
use fo::machines::recipes;
use fo::machines::{self, Kind, Machine, Open, World};
use mod_api::*;
use rekkit_core::fluid::FluidStack;
use rekkit_hooks::power::MJ;
use rekkit_hooks::rf::RF;
use rekkit_hooks::{Entity, Game, machine};
use std::cell::Cell;

/// What the clients are shown of a ghost grid.
const GHOSTS: &str = "ghosts";
/// The button that is the socket; those below it are the grid's cells.
const SOCKET: i32 = 9;

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ALL {
        let spec = kind.spec();
        let id = format!("forestry:{}", spec.name);
        let entity = r.block_entity_type(spec.name).blocks(&[spec.name]).build();
        if let Err(error) = r.block_entity_part(&entity, MachineBlock(kind)) {
            log::error!("{id}: {error:?}");
        }
        let block = r.block_key(&id);
        let mut inputs: Vec<usize> = spec.inputs.clone().collect();
        inputs.extend(spec.more_inputs);
        r.block_container(
            &block,
            ModContainer {
                slots: spec.slots,
                menu: (kind != Kind::Rainmaker).then(|| id.as_str().into()),
                inputs,
                outputs: spec.outputs.to_vec(),
                faces: std::array::from_fn(|_| (0..spec.slots).collect()),
            },
        );
        r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
            pipe_items(kind, host, at)
        });
        r.menu_part(&id, SlotRules(kind));
        let open = |wanted: fn(Open) -> bool| {
            let tanks = spec.tanks.iter().enumerate();
            let these = tanks.filter(move |(_, tank)| wanted(tank.open));
            these.map(|(i, _)| i).collect::<Vec<_>>()
        };
        if !spec.tanks.is_empty() {
            let mut tanks = ModFluidTanks::default();
            tanks.tanks = spec.tanks.iter().map(|tank| tank.mb as i32).collect();
            tanks.inputs = open(|open| matches!(open, Open::Both | Open::In));
            tanks.outputs = open(|open| matches!(open, Open::Both | Open::Out));
            let shown = open(|open| open != Open::Closed);
            tanks.faces = std::array::from_fn(|_| shown.clone());
            let filter = |tank: &machines::TankSpec| tank.filter.iter().map(|id| id.to_string());
            tanks.filters = spec.tanks.iter().map(|t| filter(t).collect()).collect();
            r.block_fluids(&block, tanks);
        }
        if spec.energy.is_some() {
            let store = move |at| Store {
                at,
                capacity: kind.capacity(),
                max_in: kind.max_in(),
            };
            r.block_entity_capability(&MJ, &entity, move |_, at| Some(Box::new(store(at))));
            r.block_entity_capability(&RF, &entity, move |_, at| Some(Box::new(store(at))));
        }
    }
}

struct MachineBlock(Kind);

/// The machine at a block as its rules see it: the world, and the machine's own place in it.
struct Around<'a, 'b> {
    game: &'a mut Game<'b>,
    pos: [i32; 3],
}

impl World for Around<'_, '_> {
    fn tagged(&self, item: &str, tag: &str) -> bool {
        let tags = self.game.host.tags();
        let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
        let item = self.game.key(item);
        item.zip(key)
            .and_then(|(item, key)| tags.is_in_tag(item, key))
            == Some(true)
    }

    fn max_stack(&self, item: &str) -> u32 {
        stack_size(self.game.host, self.game.key(item))
    }

    fn filled(&self, empty: &str, fluid: &str) -> Option<(String, u32)> {
        let full = recipes::filled(empty, fluid)?;
        self.game.key(&full)?;
        Some((full, 1000))
    }

    fn contents(&self, filled: &str) -> Option<(FluidStack, Option<String>)> {
        recipes::contents(filled)
    }

    fn light_above(&self) -> i32 {
        let [x, y, z] = self.pos;
        let (block, sky) = self.game.native_light([x, y + 1, z]);
        // By day the sky's light, at night a tenth of it, as the world's own light value.
        let night = !(0..13_000).contains(&self.game.native_day_time().rem_euclid(24_000));
        let sky = i32::from(sky) - if night { 11 } else { 0 };
        sky.max(i32::from(block))
    }

    fn powered(&self) -> bool {
        self.game.native_neighbor_signal(self.pos) > 0
    }

    fn raining(&self) -> bool {
        self.game.native_weather().0 > 0.2
    }

    fn sees_sky(&self) -> bool {
        let [x, y, z] = self.pos;
        let above = self.game.level.can_see_sky(&*self.game.host, [x, y + 1, z]);
        above == Some(true)
    }

    fn rainy_biome(&self) -> bool {
        let biome = self.game.level.biome_at(&*self.game.host, self.pos);
        biome.is_some_and(|id| !DRY.iter().any(|dry| id.contains(dry)))
    }

    fn clock(&self) -> i64 {
        // Each machine's own offset (`TileForestry.tickCount`), so they do not all work in the same tick.
        let [x, y, z] = self.pos.map(i64::from);
        self.game.game_time() + (x * 31 + y * 17 + z * 7).rem_euclid(256)
    }

    fn set_rain(&mut self, ticks: Option<i32>) {
        let raining = ticks.is_some();
        let (clear, wet) = if raining {
            (0, ticks.unwrap_or(0))
        } else {
            (6000, 0)
        };
        let level = self.game.level;
        level.set_weather(&mut *self.game.host, clear, wet, raining, false);
    }
}

/// The biomes without rain or snow.
const DRY: [&str; 9] = [
    "desert",
    "badlands",
    "savanna",
    "nether",
    "soul_sand_valley",
    "crimson_forest",
    "warped_forest",
    "basalt_deltas",
    "the_end",
];

/// The machine with its items, tanks and energy, out of its block entity.
fn load(game: &Game, kind: Kind, entity: &Entity) -> Machine {
    let mut state: Machine = machine::load(&entity.nbt).unwrap_or_default();
    state.slots = entity
        .items
        .iter()
        .map(|item| item.as_ref().map(|item| held(game, item)))
        .collect();
    state.slots.resize(kind.spec().slots, None);
    let tanks = kind.spec().tanks.iter().enumerate();
    state.tanks = tanks
        .map(|(i, tank)| machine::tank(&entity.nbt, i, tank.mb))
        .collect();
    state.energy = energy(&entity.nbt);
    state.board = circuits::board(&entity.nbt);
    state
}

/// Writes the slots that changed.
pub(super) fn save_slots(
    game: &Game,
    entity: &mut Entity,
    before: &[Option<machines::Held>],
    after: &[Option<machines::Held>],
) {
    for (slot, (was, now)) in before.iter().zip(after).enumerate() {
        if was == now {
            continue;
        }
        let Some(item) = entity.items.get_mut(slot) else {
            continue;
        };
        *item = now.as_ref().and_then(|now| {
            let made = engine_stack(game, now);
            if made.is_none() {
                log::error!("there is no item {}", now.item_id);
            }
            made
        });
    }
}

fn save(game: &Game, entity: &mut Entity, before: &[Option<machines::Held>], state: &Machine) {
    save_slots(game, entity, before, &state.slots);
    if !state.tanks.is_empty() {
        machine::set_tanks(&mut entity.nbt, &state.tanks.iter().collect::<Vec<_>>());
    }
    entity.nbt.insert(ENERGY.into(), Tag::Int(state.energy));
    machine::store(&mut entity.nbt, state);
}

/// The grid's cells and what they make, for the clients.
fn ghosts(kind: Kind, state: &Machine, world: &dyn World) -> screens::Ghosts {
    let product = match kind {
        Kind::Carpenter => state.carpenter(world).map(|r| (r.product, r.count)),
        _ => state.fabrication(world).map(|r| (r.product, r.count)),
    };
    (state.grid.clone(), product)
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut state = load(game, kind, entity);
    let before = state.slots.clone();
    let clock = game.game_time().unsigned_abs();
    let [x, y, z] = pos.map(|v| u64::from(v as u32));
    let mut rng = super::rolls(clock ^ x << 40 ^ y << 20 ^ z);
    let mut around = Around { game, pos };
    let done = state.tick(kind, &mut around, &mut rng);
    entity.data = screens::data(kind, &state, &around);
    let shown = kind.has_grid() && {
        let seen = ghosts(kind, &state, &around);
        machine::put(&mut entity.nbt, GHOSTS, &seen)
    };
    save(game, entity, &before, &state);
    if shown {
        game.sync(pos);
    }
    if done.activated {
        let at = pos.map(|v| f64::from(v) + 0.5);
        game.play_sound("minecraft:entity.lightning_bolt.thunder", at, 4.0, 0.7);
    }
}

#[mod_api::horizon_part]
impl BlockPart for MachineBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = facing_toward(event.context.yaw);
        let turned = event
            .state
            .with(&level.block_states(), "facing", facing)
            .ok()?;
        Some(Some(turned))
    }

    /// A substrate starts the rainmaker by hand; a container fills or empties another's tank.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let item = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(item));
        if self.0 != Kind::Rainmaker {
            let used = !game.is_sneaking()
                && containers::click_tank(&mut game, event.click.pos, event.click.hit.face);
            return used.then_some(InteractionResult::Success);
        }
        let id = game.item_id(item.item());
        recipes::substrate(&id)?;
        let started = game.native_with_mod_block_entity(event.click.pos, |entity| {
            let mut state: Machine = machine::load(&entity.nbt).unwrap_or_default();
            let started = state.add_charge(&id);
            if started {
                machine::store(&mut entity.nbt, &state);
            }
            started
        })?;
        if started {
            game.consume_held();
        }
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if self.0 == Kind::Rainmaker {
            return None;
        }
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        game.open_menu(event.click.pos, player)
            .then_some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MachineBlock {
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

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        if let Some(shown) = event.entity.nbt.get(&GHOSTS.into()) {
            sent.insert(GHOSTS.into(), shown.clone());
        }
        Some(sent)
    }

    /// The board in the socket falls out with the block.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(circuits::fallen(&event.entity.nbt));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        screens::screen(self.0)
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let ledger = screens::ledger(self.0, event.data);
        ledger
            .and_then(|ledger| ledger.click(event.at, event.right))
            .or_else(|| screens::on_socket(self.0, event.at).then_some(SOCKET))
            .or_else(|| screens::cell_under(self.0, event.at))
    }

    fn screen_tooltip(&self, _: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if let Some(ledger) = screens::ledger(self.0, event.data) {
            event.lines.extend(ledger.tooltip(event.at));
        }
        if screens::on_socket(self.0, event.at)
            && let Some(board) = screens::board(event.data)
        {
            event.lines.extend(circuits::lines(&board));
        }
    }

    /// A ghost cell takes the kind of item on the cursor, or is cleared.
    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id == SOCKET && screens::socket(self.0).is_some() {
            circuits::click(host, event, Socket::Machine);
            return;
        }
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let cell = usize::try_from(event.context.id).ok().filter(|i| *i < 9);
        let Some(cell) = cell.filter(|_| self.0.has_grid()) else {
            return;
        };
        let mut state: Machine = machine::load(&event.entity.nbt).unwrap_or_default();
        state.grid.resize(9, String::new());
        let carried = event.carried.as_ref();
        state.grid[cell] = carried.map_or(String::new(), |stack| game.item_id(stack.item()));
        machine::store(&mut event.entity.nbt, &state);
        game.sync(event.context.pos);
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let level = host.client_session().client_level();
        let seen = level.zip(event.pos).and_then(|(level, pos)| {
            let nbt = host.block_entity(level, pos)?.data(host)?;
            machine::get::<screens::Ghosts>(&nbt, GHOSTS)
        });
        screens::draw(self.0, host, event, seen.filter(|_| self.0.has_grid()));
    }
}

/// What a player may put in each slot; what a machine made can only be taken.
struct SlotRules(Kind);

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Main) {
            return;
        }
        let tags = host.tags();
        let item = event.stack.item();
        let tagged = |tag: &str| {
            let key = Identifier::parse(tag).ok().and_then(|id| tags.key(&id));
            key.and_then(|key| tags.is_in_tag(item, key)) == Some(true)
        };
        let id = item.id(host).to_string();
        let menu = Shelf { tagged: &tagged };
        let state = Machine::default();
        event.may_place &= machines::accepts(self.0, &state, &menu, event.slot, &id, false);
    }
}

/// The items alone, for the slot rules: nothing of the world counts there.
struct Shelf<'a> {
    tagged: &'a dyn Fn(&str) -> bool,
}

impl World for Shelf<'_> {
    fn tagged(&self, _: &str, tag: &str) -> bool {
        (self.tagged)(tag)
    }
    fn max_stack(&self, _: &str) -> u32 {
        64
    }
    fn filled(&self, empty: &str, fluid: &str) -> Option<(String, u32)> {
        recipes::filled(empty, fluid).map(|full| (full, 1000))
    }
    fn contents(&self, filled: &str) -> Option<(FluidStack, Option<String>)> {
        recipes::contents(filled)
    }
    fn light_above(&self) -> i32 {
        0
    }
    fn powered(&self) -> bool {
        false
    }
    fn raining(&self) -> bool {
        false
    }
    fn sees_sky(&self) -> bool {
        false
    }
    fn rainy_biome(&self) -> bool {
        false
    }
    fn clock(&self) -> i64 {
        0
    }
    fn set_rain(&mut self, _: Option<i32>) {}
}

thread_local! {
    /// Set while the engine's own item handler is asked for, so that this one does not answer itself.
    static ASKING: Cell<bool> = const { Cell::new(false) };
}

/// The slots as pipes and hoppers see them, by a block's slot rules (`canInsertItem`, `canExtractItem`).
struct Items<R> {
    rules: R,
    at: BlockSide,
    own: Capability<dyn ResourceHandler<ItemResource>>,
}

/// What a pipe may put in a slot and take out of it.
pub trait PipeRules: Send + Sync + 'static {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool;
    fn gives(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool;
}

/// The block's own item handler behind `rules`.
pub fn pipe_items<R: PipeRules>(
    rules: R,
    host: &mut dyn ServerHost,
    at: BlockSide,
) -> Option<Box<dyn ResourceHandler<ItemResource>>> {
    if ASKING.replace(true) {
        return None;
    }
    let own = at.level.capability(host, &ITEMS, at.pos, at.side);
    ASKING.set(false);
    Some(Box::new(Items {
        rules,
        at,
        own: own?,
    }))
}

impl PipeRules for Kind {
    fn takes(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        let mut game = Game::at(host, at.level);
        let id = game.item_id(item);
        let state = game.native_with_mod_block_entity(at.pos, |entity| {
            machine::load::<Machine>(&entity.nbt).unwrap_or_default()
        });
        let around = Around {
            game: &mut game,
            pos: at.pos,
        };
        let raining = around.raining();
        machines::accepts(
            *self,
            &state.unwrap_or_default(),
            &around,
            slot,
            &id,
            raining,
        )
    }

    fn gives(&self, host: &mut dyn ServerHost, at: &BlockSide, slot: usize, item: ItemKey) -> bool {
        machines::gives(*self, slot, &Game::at(host, at.level).item_id(item))
    }
}

/// A block asked without a side is not asked by a pipe: the game itself then sees every slot.
impl<R: PipeRules> Items<R> {
    fn takes(&self, host: &mut dyn ServerHost, slot: usize, item: &ItemResource) -> bool {
        self.at.side.is_none() || self.rules.takes(host, &self.at, slot, item.item())
    }

    fn gives(&self, host: &mut dyn ServerHost, slot: usize, item: &ItemResource) -> bool {
        self.at.side.is_none() || self.rules.gives(host, &self.at, slot, item.item())
    }
}

impl<R: PipeRules> ResourceHandler<ItemResource> for Items<R> {
    fn size(&self, host: &mut dyn ServerHost) -> usize {
        self.own.size(host)
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        self.own.resource(host, index)
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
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
        if !self.gives(host, index, resource) {
            return 0;
        }
        self.own.extract(host, tx, index, resource, amount)
    }
}
