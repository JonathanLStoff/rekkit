//! The five engines (`BlockEngine`, `TileEngine`, `TileGenerator`, `RenderEngine`).

use super::{circuits, facing_toward, items, machines, screens};
use fo::circuits::{Board, Socket};
use fo::engines::{self, Kind, Shown, State, TANK_MB};
use fo::machines::recipes::{FLUIDS, contents};
use mod_api::*;
use rekkit_core::fluid::FluidTank;
use rekkit_core::materials::is_wrench;
use rekkit_core::side::Direction as Side;
use rekkit_hooks::eu::{self, EU, EU_ITEM, EuTile};
use rekkit_hooks::model_box::{ModelBox, lay};
use rekkit_hooks::page::Page;
use rekkit_hooks::power::{self, MJ, MjReceiver, MjStore};
use rekkit_hooks::rf::{self, RF, RfReceiver, RfStore};
use rekkit_hooks::{Entity, Game, Stack, game, machine};

const ENGINES: [(&str, Kind); 5] = [
    ("engine_peat", Kind::Peat),
    ("engine_biogas", Kind::Biogas),
    ("engine_clockwork", Kind::Clockwork),
    ("engine_electric", Kind::Electric),
    ("engine_generator", Kind::Generator),
];

/// In the order of `Side::ALL`.
const SIDE_NAMES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const ENERGY: &str = "energy";
const SHOWN: &str = "shown";

pub fn register(r: &mut dyn Registrar) {
    let peats = engines::PEATS.map(|id| r.item_key(id));
    for (name, kind) in ENGINES {
        let id = format!("forestry:{name}");
        let block = r.block_key(&id);
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, EngineBlock { kind, peats }) {
            log::error!("{id}: {error:?}");
        }
        if !matches!(kind, Kind::Generator) {
            r.block_entity_capability(&MJ, &entity, move |_, at| {
                Some(Box::new(Receiver { at, kind }))
            });
            r.block_entity_capability(&RF, &entity, move |_, at| {
                Some(Box::new(Receiver { at, kind }))
            });
        }
        if matches!(kind, Kind::Electric | Kind::Generator) {
            r.block_entity_capability(&EU, &entity, move |_, at| {
                Some(Box::new(Terminal { at, kind }))
            });
        }
        if kind != Kind::Clockwork {
            let (slots, outputs) = if kind == Kind::Peat {
                (5, vec![1, 2, 3, 4])
            } else {
                (1, vec![0])
            };
            r.block_container(
                &block,
                ModContainer {
                    slots,
                    menu: Some(id.clone()),
                    inputs: vec![0],
                    outputs,
                    faces: std::array::from_fn(|_| (0..slots).collect()),
                },
            );
            r.block_entity_capability_before_game(&ITEMS, &entity, move |host, at| {
                machines::pipe_items(SlotRules(kind), host, at)
            });
            r.menu_part(&id, SlotRules(kind));
        }
        if matches!(kind, Kind::Biogas | Kind::Generator) {
            let ids = |fluids: &[&str]| fluids.iter().map(|id| id.to_string()).collect();
            let mut tanks = ModFluidTanks::default();
            if kind == Kind::Biogas {
                // Fuel, heating lava, and the burn tank that no face reaches.
                tanks.tanks = vec![TANK_MB as i32; 3];
                tanks.inputs = vec![0, 1];
                tanks.outputs = vec![0];
                tanks.faces = std::array::from_fn(|_| vec![0, 1]);
                tanks.filters = vec![ids(&engines::BIOGAS_FUELS), ids(&["minecraft:lava"])];
            } else {
                tanks.tanks = vec![TANK_MB as i32];
                tanks.inputs = vec![0];
                tanks.faces = std::array::from_fn(|_| vec![0]);
                tanks.filters = vec![ids(&engines::GENERATOR_FUELS)];
            }
            r.block_fluids(&block, tanks);
        }
    }
}

#[derive(Clone, Copy)]
struct EngineBlock {
    kind: Kind,
    peats: [ItemKey; 2],
}

fn int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

fn beside(pos: [i32; 3], side: Side) -> [i32; 3] {
    let [x, y, z] = side.offset();
    [pos[0] + x, pos[1] + y, pos[2] + z]
}

fn facing(game: &Game, pos: [i32; 3]) -> Side {
    let facing = game.native_block_property(pos, "facing");
    let at = facing.and_then(|name| SIDE_NAMES.iter().position(|&n| n == name));
    at.map_or(Side::Up, |at| Side::ALL[at])
}

/// What an engine pushes into: RF where the neighbour takes it, else MJ.
enum Outlet {
    Rf(Capability<dyn RfReceiver>),
    Mj(Capability<dyn MjReceiver>),
}

impl Outlet {
    fn of(game: &mut Game, pos: [i32; 3], side: Side) -> Option<Self> {
        if let Some(rf) = rf::receiver(game, pos, side)
            && rf.store(game.host).max_receive > 0
        {
            return Some(Self::Rf(rf));
        }
        power::receiver(game, pos, side).map(Self::Mj)
    }

    /// The RF it would take now of the `rf` in store.
    fn wants(&self, host: &mut dyn ServerHost, rf: i32) -> i32 {
        match self {
            Self::Rf(to) => to.receive_rf(host, most(rf), true) as i32,
            Self::Mj(to) => {
                let store = to.store(host);
                let room = (store.capacity - store.stored).min(store.max_in);
                engines::offer(rf, store.min_in, room)
            }
        }
    }

    /// Hands over `rf`, and gives what was taken.
    fn push(&self, host: &mut dyn ServerHost, rf: i32) -> i32 {
        match self {
            Self::Rf(to) => to.receive_rf(host, most(rf), false) as i32,
            Self::Mj(to) => {
                to.receive(host, f64::from(rf) / f64::from(engines::RF_PER_MJ));
                rf
            }
        }
    }
}

/// The most one push offers of the `rf` in store.
fn most(rf: i32) -> u64 {
    rf.clamp(0, engines::TRANSFER) as u64
}

/// A wrench's turn: an engine goes to the next side with something to power
/// (`TileEngine.rotate`), the generator round the compass.
fn turn(game: &mut Game, pos: [i32; 3], kind: Kind) {
    let from = facing(game, pos);
    let side = if kind == Kind::Generator {
        let round = [Side::North, Side::East, Side::South, Side::West];
        let at = round.iter().position(|&s| s == from).unwrap_or(0);
        Some(round[(at + 1) % 4])
    } else {
        let at = from as usize;
        let mut sides = (1..=6).map(|i| Side::ALL[(at + i) % 6]);
        sides.find(|&side| Outlet::of(game, pos, side).is_some())
    };
    if let Some(side) = side {
        game.native_set_block_property(pos, "facing", SIDE_NAMES[side as usize]);
    }
}

#[mod_api::horizon_part]
impl BlockPart for EngineBlock {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = if self.kind == Kind::Generator {
            facing_toward(event.context.yaw)
        } else {
            // An engine points at the block it is placed against.
            let face = event.context.face;
            let side = Side::ALL.into_iter().find(|&s| game::face(s) == face)?;
            SIDE_NAMES[side.opposite() as usize]
        };
        let states = level.block_states();
        event.state.with(&states, "facing", facing).ok().map(Some)
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if self.kind == Kind::Generator {
            return;
        }
        if let Some(mut game) = Game::new(host) {
            let side = facing(&game, event.pos);
            if Outlet::of(&mut game, event.pos, side).is_none() {
                turn(&mut game, event.pos, self.kind);
            }
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        let id = game.item_id(held.item());
        if !is_wrench(&id) {
            let used = !game.is_sneaking()
                && items::click_tank(&mut game, event.click.pos, event.click.hit.face);
            return used.then_some(InteractionResult::Success);
        }
        turn(&mut game, event.click.pos, self.kind);
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if self.kind != Kind::Clockwork || event.click.stack.is_some() {
            return None;
        }
        wind(&mut Game::new(host)?, event.click.pos, event.click.player);
        Some(InteractionResult::Success)
    }
}

fn wind(game: &mut Game, pos: [i32; 3], player: u128) {
    let wound = game.native_with_mod_block_entity(pos, |entity| {
        let mut state: State = machine::load(&entity.nbt).unwrap_or_default();
        let hurts = state.wind();
        machine::store(&mut entity.nbt, &state);
        hurts
    });
    let Some(hurts) = wound.flatten() else {
        return;
    };
    if let Some(player) = game.host.player(player) {
        player.add_exhaustion(game.host, 0.05);
    }
    let entity = game.level.entity_by_uuid(&*game.host, EntityUuid(player));
    if let Some(entity) = entity.filter(|_| hurts) {
        let _ = entity.hurt(game.host, "minecraft:generic", 6.0, None, None);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EngineBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let peat = event.slot == 0 && self.peats.contains(&event.stack.item());
        (self.kind == Kind::Peat && !peat).then_some(false)
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        tick(&mut game, event.pos, &mut entity, self.kind);
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let shown: Shown = machine::get(&event.entity.nbt, SHOWN)?;
        let mut sent = Compound::default();
        machine::put(&mut sent, SHOWN, &shown);
        Some(sent)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state);
        let front = state
            .as_deref()
            .and_then(|s| s.split_once("facing=")?.1.split([',', ']']).next());
        draw(
            self.kind,
            &event.entity.nbt,
            front.unwrap_or("up"),
            event.draw,
        );
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let slots: &[[f32; 2]] = match self.kind {
            Kind::Peat => &[
                [44.0, 46.0],
                [98.0, 35.0],
                [98.0, 53.0],
                [116.0, 35.0],
                [116.0, 53.0],
            ],
            Kind::Biogas => &[[143.0, 40.0]],
            Kind::Clockwork => return None,
            Kind::Electric => &[[84.0, 53.0]],
            Kind::Generator => &[[22.0, 38.0]],
        };
        Some(Screen {
            width: 176.0,
            height: 166.0,
            slots: slots.iter().copied().map(Some).collect(),
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        screen(self.kind, event.data, event.origin, event.draw);
        if let Some(board) = board(event.data) {
            circuits::draw(host, event.draw, event.origin, &board, SOCKET);
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if self.kind == Kind::Electric && event.context.id == 0 {
            circuits::click(host, event, Socket::Engine);
        }
    }

    /// The board in the socket falls out with the block.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(circuits::fallen(&event.entity.nbt));
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if on_socket(self.kind, event.at) {
            return Some(0);
        }
        ledger(self.kind, event.data)?.click(event.at, event.right)
    }

    fn screen_tooltip(&self, _: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if let Some(ledger) = ledger(self.kind, event.data) {
            event.lines.extend(ledger.tooltip(event.at));
        }
        if let Some(board) = board(event.data).filter(|_| on_socket(self.kind, event.at)) {
            event.lines.extend(circuits::lines(&board));
        }
    }
}

#[derive(Clone, Copy)]
struct SlotRules(Kind);

impl SlotRules {
    /// `canSlotAccept`, but for the charge of a battery.
    fn accepts(self, slot: usize, id: &str) -> bool {
        let fluid = || contents(id).map(|(fluid, _)| fluid.fluid_id);
        slot == 0
            && match self.0 {
                Kind::Peat => engines::PEATS.contains(&id),
                Kind::Biogas => fluid().is_some_and(|id| {
                    id == "minecraft:lava" || engines::BIOGAS_FUELS.contains(&id.as_str())
                }),
                Kind::Generator => {
                    fluid().is_some_and(|id| engines::GENERATOR_FUELS.contains(&id.as_str()))
                }
                Kind::Electric => true,
                Kind::Clockwork => false,
            }
    }
}

/// Only the peat engine gives a pipe anything: its ash.
impl machines::PipeRules for SlotRules {
    fn takes(&self, host: &mut dyn ServerHost, _: &BlockSide, slot: usize, item: ItemKey) -> bool {
        let id = item.id(&*host).to_string();
        self.accepts(slot, &id) && (self.0 != Kind::Electric || EU_ITEM.covers(&*host, item))
    }

    fn gives(&self, _: &mut dyn ServerHost, _: &BlockSide, slot: usize, _: ItemKey) -> bool {
        self.0 == Kind::Peat && slot > 0
    }
}

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if !matches!(event.container, MenuContainer::Main) {
            return;
        }
        let id = event.stack.item().id(host).to_string();
        let battery = self.0 != Kind::Electric || EU_ITEM.covers(host, event.stack.item());
        event.may_place &= battery && self.accepts(event.slot, &id);
    }
}

fn load(nbt: &Compound) -> State {
    State {
        board: circuits::board(nbt),
        ..machine::load(nbt).unwrap_or_default()
    }
}

fn tick(game: &mut Game, pos: [i32; 3], entity: &mut Entity, kind: Kind) {
    let mut state = load(&entity.nbt);
    let mut tanks: [FluidTank; 3] = std::array::from_fn(|i| machine::tank(&entity.nbt, i, TANK_MB));
    let now = game.game_time();
    if matches!(kind, Kind::Biogas | Kind::Generator) && now % 20 == 0 {
        drain_container(game, entity, &mut tanks, kind);
    }
    let data = if kind == Kind::Generator {
        state.generate(&mut tanks[0]);
        give_eu(game, pos, &mut state);
        data(kind, &state, &tanks, 0, 0)
    } else {
        let mut rf = int(&entity.nbt, ENERGY);
        let redstone = kind == Kind::Clockwork || game.native_neighbor_signal(pos) > 0;
        run(
            game, pos, entity, kind, redstone, &mut state, &mut rf, &mut tanks,
        );
        entity.nbt.insert(ENERGY.into(), Tag::Int(rf));
        let stage = state.stage(kind).name();
        if game.native_block_property(pos, "stage").as_deref() != Some(stage) {
            game.native_set_block_property(pos, "stage", stage);
        }
        let mut shown: Shown = machine::get(&entity.nbt, SHOWN).unwrap_or_default();
        shown.update(now, state.piston_speed(kind), state.active);
        if machine::put(&mut entity.nbt, SHOWN, &shown) {
            game.sync(pos);
        }
        let output = state.output(kind, redstone, &tanks[2]);
        data(kind, &state, &tanks, rf, output)
    };
    machine::store(&mut entity.nbt, &state);
    match kind {
        Kind::Biogas => {
            let [fuel, heating, burn] = &tanks;
            machine::set_tanks(&mut entity.nbt, &[fuel, heating, burn]);
        }
        Kind::Generator => machine::set_tanks(&mut entity.nbt, &[&tanks[0]]),
        _ => {}
    }
    if kind != Kind::Clockwork {
        entity.data = data;
    }
}

/// One tick of a piston engine, in `updateServerSide`'s order.
#[allow(clippy::too_many_arguments)]
fn run(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    kind: Kind,
    redstone: bool,
    state: &mut State,
    rf: &mut i32,
    tanks: &mut [FluidTank; 3],
) {
    state.check_cooldown(kind);
    let side = facing(game, pos);
    let outlet = Outlet::of(game, pos, side);
    let offer = outlet.as_ref().map(|outlet| outlet.wants(game.host, *rf));
    if state.stroke(kind, redstone, offer.map(|rf| rf > 0))
        && let Some(outlet) = outlet
        && let Some(push) = offer.filter(|&push| push > 0)
    {
        *rf -= outlet.push(game.host, push);
    }
    state.change_heat(kind, *rf, redstone, tanks);
    if !state.may_burn(kind) {
        *rf = (*rf - 20).max(0);
    } else {
        match kind {
            Kind::Peat => burn_peat(game, pos, entity, state, rf, redstone),
            Kind::Biogas => state.burn_biogas(rf, redstone, tanks),
            Kind::Clockwork => state.unwind(rf),
            Kind::Electric => state.burn_electric(rf, redstone),
            Kind::Generator => {}
        }
    }
    if kind == Kind::Electric && redstone && !state.cooldown {
        discharge_battery(game, entity, state);
    }
    if kind == Kind::Peat && game.game_time() % 40 == 0 {
        dump_ash(game, pos, entity);
    }
}

fn slot(entity: &Entity, at: usize) -> Option<&ItemStack> {
    entity.items.get(at)?.as_ref()
}

fn one(item: String, count: u32) -> Stack {
    Stack {
        item,
        count,
        damage: 0,
        extra: None,
    }
}

fn burn_peat(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    state: &mut State,
    rf: &mut i32,
    redstone: bool,
) {
    const ASH: &str = "forestry:ash";
    if entity.items.len() < 5 {
        entity.items.resize(5, None);
    }
    let fuel = slot(entity, 0).map(|item| game.item_id(item.item()));
    let waste = (1..5).find(|&at| {
        slot(entity, at).is_none_or(|item| item.count() < 64 && game.item_id(item.item()) == ASH)
    });
    let done = state.burn_peat(rf, redstone, fuel.as_deref(), waste.is_some());
    if done.ate {
        entity.items[0] = slot(entity, 0).cloned().and_then(|item| item.shrink(1));
    }
    if done.ash
        && let Some(at) = waste
    {
        let count = slot(entity, at).map_or(0, |item| item.count()) + 1;
        if let Some(ash) = game.engine(&one(ASH.to_string(), count)) {
            entity.items[at] = Some(ash);
            dump_ash(game, pos, entity);
        }
    }
}

/// Moves one stack of ash into a neighbouring inventory (`dumpStash`).
fn dump_ash(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let ash = (1..entity.items.len()).find_map(|at| {
        let stack = game.stack(slot(entity, at)?);
        (stack.item == "forestry:ash").then_some((at, stack))
    });
    let Some((at, stack)) = ash else { return };
    for side in Side::ALL {
        let into = game::face(side.opposite());
        let left = game.native_insert_item(beside(pos, side), into, stack.clone());
        if left.as_ref().map_or(0, |left| left.count) < stack.count {
            entity.items[at] = left.and_then(|left| game.engine(&left));
            return;
        }
    }
}

/// Empties a full container from slot 0 into its tank, if all of it fits
/// (`FluidHelper.drainContainers`).
fn drain_container(game: &mut Game, entity: &mut Entity, tanks: &mut [FluidTank; 3], kind: Kind) {
    let Some(item) = slot(entity, 0).cloned() else {
        return;
    };
    let Some((fluid, empty)) = contents(&game.item_id(item.item())) else {
        return;
    };
    let id = fluid.fluid_id.as_str();
    let tank = match kind {
        Kind::Biogas if id == "minecraft:lava" => 1,
        Kind::Biogas if engines::BIOGAS_FUELS.contains(&id) => 0,
        Kind::Generator if engines::GENERATOR_FUELS.contains(&id) => 0,
        _ => return,
    };
    // A stack has no second place for the buckets it leaves.
    if (empty.is_some() && item.count() > 1)
        || tanks[tank].fill(fluid.clone(), false) != fluid.amount_mb
    {
        return;
    }
    tanks[tank].fill(fluid, true);
    entity.items[0] = match empty {
        Some(empty) => game.engine(&one(empty, 1)),
        None => item.shrink(1),
    };
}

/// Draws up to 15 EU from the battery into the sink. The entity is out of the level while it
/// ticks, so the battery is worked on as a stack of its own.
fn discharge_battery(game: &mut Game, entity: &mut Entity, state: &mut State) {
    let room = (state.electric_store() - state.eu).min(15.0) as i32;
    let Some(battery) = slot(entity, 0).cloned().filter(|_| room > 0) else {
        return;
    };
    let done = game.host.transaction(|host, tx| {
        let Ok(Some(place)) = host.scratch_stack(tx, battery.clone()) else {
            return Err(());
        };
        let cell = place.capability(host, &EU_ITEM);
        let gave = cell.map_or(0, |cell| cell.discharge(host, room, 3, false));
        Ok((gave, host.scratch_take(tx, &place)))
    });
    if let Ok((gave, left)) = done
        && gave > 0
    {
        state.eu += f64::from(gave);
        entity.items[0] = left;
    }
}

/// One low-voltage packet a tick, to the first neighbour that wants it (`BasicSource`).
fn give_eu(game: &mut Game, pos: [i32; 3], state: &mut State) {
    let packet = (state.eu as i32).min(32);
    if packet <= 0 {
        return;
    }
    for side in Side::ALL {
        let Some(sink) = eu::tile(game, beside(pos, side), side.opposite()) else {
            continue;
        };
        if sink.takes(game.host) && sink.demand(game.host) > 0 {
            state.eu -= f64::from(packet - sink.inject(game.host, packet));
            return;
        }
    }
}

/// A piston engine's store. As MJ every side takes, so one engine drives another; as RF it only
/// shows (`TileEngine` is no `IEnergyReceiver`, it pushes by itself).
struct Receiver {
    at: BlockSide,
    kind: Kind,
}

impl MjReceiver for Receiver {
    fn store(&self, host: &mut dyn ServerHost) -> MjStore {
        let mut game = Game::at(host, self.at.level);
        let rf = game.native_with_mod_block_entity(self.at.pos, |e| int(&e.nbt, ENERGY));
        let mj = |rf: i32| f64::from(rf) / f64::from(engines::RF_PER_MJ);
        rf.map_or_else(MjStore::default, |rf| MjStore {
            stored: mj(rf),
            capacity: mj(self.kind.capacity()),
            min_in: 0.0,
            max_in: mj(engines::TRANSFER),
        })
    }

    fn receive(&self, host: &mut dyn ServerHost, mj: f64) {
        let mut game = Game::at(host, self.at.level);
        let rf = (mj * f64::from(engines::RF_PER_MJ)).round() as i32;
        let rf = rf.clamp(0, engines::TRANSFER);
        game.native_with_mod_block_entity(self.at.pos, |entity| {
            let stored = (int(&entity.nbt, ENERGY) + rf).min(self.kind.capacity());
            entity.nbt.insert(ENERGY.into(), Tag::Int(stored));
        });
    }
}

impl RfReceiver for Receiver {
    fn store(&self, host: &mut dyn ServerHost) -> RfStore {
        let mut game = Game::at(host, self.at.level);
        let rf = game.native_with_mod_block_entity(self.at.pos, |e| int(&e.nbt, ENERGY));
        RfStore {
            stored: rf.unwrap_or(0).max(0) as u64,
            capacity: self.kind.capacity() as u64,
            max_receive: 0,
            max_extract: 0,
        }
    }

    fn receive_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }

    fn extract_rf(&self, _: &mut dyn ServerHost, _: u64, _: bool) -> u64 {
        0
    }
}

/// The EU side of the electrical engine (a tier 3 sink) and of the generator (a source).
struct Terminal {
    at: BlockSide,
    kind: Kind,
}

impl EuTile for Terminal {
    fn takes(&self, _: &mut dyn ServerHost) -> bool {
        self.kind == Kind::Electric
    }

    fn demand(&self, host: &mut dyn ServerHost) -> i32 {
        if self.kind != Kind::Electric {
            return 0;
        }
        let mut game = Game::at(host, self.at.level);
        let state = game.native_with_mod_block_entity(self.at.pos, |entity| load(&entity.nbt));
        state.map_or(0, |s| (s.electric_store() - s.eu).max(0.0).ceil() as i32)
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        if self.kind != Kind::Electric {
            return packet;
        }
        let mut game = Game::at(host, self.at.level);
        if packet > 512 {
            game.set_block(self.at.pos, "minecraft:air");
            return 0;
        }
        let left = game.native_with_mod_block_entity(self.at.pos, |entity| {
            let mut state = load(&entity.nbt);
            if state.eu >= state.electric_store() {
                return packet;
            }
            // The whole packet is taken, over the store's size too (`BasicSink`).
            state.eu += f64::from(packet);
            machine::store(&mut entity.nbt, &state);
            0
        });
        left.unwrap_or(packet)
    }
}

/// What the screens show; the menu carries 16 bits a slot.
fn data(kind: Kind, state: &State, tanks: &[FluidTank; 3], rf: i32, output: i32) -> Vec<i32> {
    // A tank as its fluid's place in `FLUIDS` (from 1) and the pixels it fills.
    let gauge = |tank: &FluidTank, size: i64, pixels: i64| {
        let fluid = FLUIDS
            .iter()
            .position(|(id, _)| tank.fluid_id() == Some(id));
        let height = i64::from(tank.amount_mb()) * pixels / size.max(1);
        [fluid.map_or(0, |at| at as i32 + 1), height as i32]
    };
    let full = i64::from(TANK_MB);
    let mut data = match kind {
        Kind::Peat => vec![
            i32::from(!state.cooldown && state.burn > 0),
            state.burn * 12 / state.burn_total.max(1),
        ],
        Kind::Biogas => {
            let mut data = vec![((state.heat * 16 + 1000) / 2000).clamp(0, 16)];
            data.extend(gauge(&tanks[0], full, 58));
            data.extend(gauge(&tanks[1], full, 58));
            data.extend(gauge(&tanks[2], state.burn_total.into(), 16));
            data
        }
        Kind::Clockwork => Vec::new(),
        Kind::Electric => {
            let stored = |size: f64| (state.eu * size / state.electric_store()).min(size) as i32;
            vec![stored(46.0), stored(100.0)]
        }
        Kind::Generator => {
            let mut data = vec![(state.eu * 49.0 / engines::GENERATOR_STORE_EU) as i32];
            data.extend(gauge(&tanks[0], full, 58));
            data
        }
    };
    data.resize(LEDGER, 0);
    data.extend([rf & 0x7FFF, rf >> 15, output, state.heat]);
    data.extend(Board::codes(state.board.as_ref()));
    data
}

/// Where the ledger's numbers are in the data.
const LEDGER: usize = 8;

/// The electrical engine's circuit socket.
const SOCKET: [f32; 2] = [30.0, 40.0];

fn on_socket(kind: Kind, [x, y]: [f32; 2]) -> bool {
    kind == Kind::Electric && (30.0..46.0).contains(&x) && (40.0..56.0).contains(&y)
}

fn board(data: &[i32]) -> Option<Board> {
    Board::of_codes(data.get(LEDGER + 4..LEDGER + 10)?)
}

/// `EngineLedger`; the generator has none, and the clockwork engine no screen.
fn ledger(kind: Kind, data: &[i32]) -> Option<screens::Ledger> {
    if matches!(kind, Kind::Clockwork | Kind::Generator) {
        return None;
    }
    let &[low, high, output, heat] = data.get(LEDGER..LEDGER + 4)? else {
        return None;
    };
    Some(screens::Ledger {
        x: 22.0,
        lines: [
            ("Current Output:", format!("{output} RF/t")),
            ("Stored:", format!("{} RF", low | high << 15)),
            ("Heat:", format!("{:?} C", f64::from(heat) / 10.0 + 20.0)),
        ],
        tooltip: format!("{output} RF/t"),
    })
}

fn screen(kind: Kind, data: &[i32], origin: [f32; 2], draw: &mut dyn DrawContext) {
    const SIZE: [f32; 2] = [176.0, 166.0];
    let at = |i: usize| data.get(i).copied().unwrap_or(0);
    let (texture, title) = match kind {
        Kind::Peat => ("forestry:gui/engine_peat", "Peat-fired Engine"),
        Kind::Biogas => ("forestry:gui/engine_biogas", "Biogas Engine"),
        Kind::Clockwork => return,
        Kind::Electric => ("forestry:gui/engine_electric", "Electrical Engine"),
        Kind::Generator => ("forestry:gui/engine_generator", "Bio Generator"),
    };
    let mut page = Page::new(draw, origin, texture, SIZE);
    // A tank's fluid from `data[from]`, its foot at `foot`.
    let fluid = |page: &mut Page, from: usize, foot: [f32; 2]| {
        let name = usize::try_from(at(from) - 1)
            .ok()
            .and_then(|i| FLUIDS.get(i));
        if let Some((id, _)) = name {
            page.fluid(id, foot, at(from + 1) as f32);
        }
    };
    let tall = |page: &mut Page, from: usize, [x, y]: [f32; 2]| {
        fluid(page, from, [x, y + 58.0]);
        page.part([x, y], [176.0, 0.0], [16.0, 60.0]);
    };
    match kind {
        Kind::Peat if at(0) != 0 => {
            let left = at(1) as f32;
            page.part(
                [45.0, 39.0 - left],
                [176.0, 12.0 - left],
                [14.0, left + 2.0],
            );
        }
        Kind::Biogas => {
            let heat = at(0) as f32;
            page.part([53.0, 63.0 - heat], [176.0, 76.0 - heat], [4.0, heat]);
            tall(&mut page, 1, [89.0, 19.0]);
            tall(&mut page, 3, [107.0, 19.0]);
            fluid(&mut page, 5, [30.0, 63.0]);
        }
        Kind::Electric => {
            let height = at(0) as f32;
            let level: u8 = match at(1) {
                ..5 => 0,
                5..30 => 4,
                30..60 => 8,
                60..90 => 12,
                _ => 16,
            };
            page.part(
                [74.0, 71.0 - height],
                [176.0 + f32::from(level), 46.0 - height],
                [4.0, height],
            );
        }
        Kind::Generator => {
            page.part([108.0, 38.0], [176.0, 91.0], [at(0) as f32, 18.0]);
            tall(&mut page, 1, [49.0, 17.0]);
        }
        _ => {}
    }
    if let Some(ledger) = ledger(kind, data) {
        ledger.draw(&mut page);
    }
    page.title(title, SIZE[0], 6.0);
}

/// The piston and the chamber it opens; the rest of the engine is its block model.
fn draw(kind: Kind, nbt: &Compound, front: &str, draw: &mut dyn BlockEntityDrawContext) {
    const PISTON: ModelBox = ModelBox::new([2.0, 6.0, 2.0], [12.0, 4.0, 12.0], [0.0, 0.0]);
    const EXTENSION: ModelBox = ModelBox::new([3.0, 5.0, 3.0], [10.0, 2.0, 10.0], [0.0, 0.0]);
    const WHITE: u32 = 0x00FF_FFFF;
    let material = match kind {
        Kind::Peat => "copper",
        Kind::Biogas => "bronze",
        Kind::Clockwork => "clock",
        Kind::Electric => "tin",
        Kind::Generator => return,
    };
    let shown: Shown = machine::get(nbt, SHOWN).unwrap_or_default();
    let progress = shown.at(draw.game_time() as f64 + f64::from(draw.partial()));
    let step = if progress <= 0.5 {
        progress * 2.0 * 5.99
    } else {
        5.99 - (progress - 0.5) * 2.0 * 5.99
    };
    draw.push();
    let (axis, degrees) = lay(front);
    draw.rotate_about(axis, degrees, [0.5; 3]);
    let mut show = |model: ModelBox, up: f32, part: &str| {
        let sprite = format!("forestry:block/engine_{material}_{part}");
        let [x, y, z] = model.at;
        let model = ModelBox {
            at: [x, y + up, z],
            ..model
        };
        for (corners, uv) in model.quads() {
            draw.quad(&sprite, corners, uv, WHITE);
        }
    };
    show(PISTON, step, "piston");
    if step > 0.0 {
        for i in 0..=((step + 2.0) / 2.0) as u8 {
            show(EXTENSION, f32::from(i) * 2.0, "extension");
        }
    }
    draw.pop();
}
