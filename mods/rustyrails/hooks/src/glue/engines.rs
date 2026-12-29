//! The steam engines (hobbyist, commercial, industrial) and the steam turbine multiblock. An engine hands
//! MJ to the receiver on its output side; a turbine hands EU to the machines that touch it.

use super::boilers::{self, Room, STEAM, WATER, fluid_id};
use super::owner;
use super::{machines, screens, structures};
use mod_api::fluid_util::interact_with_fluid_handler;
use mod_api::*;
use rail::engine::{Engine, Kind, Sink};
use rail::factory::Turbine;
use rekkit_core::side::Direction;
use rekkit_hooks::game::face;
use rekkit_hooks::model_box::{ModelBox, lay};
use rekkit_hooks::{Entity, Game, eu, machine, power};

/// The tags the client draws the stroke from: when it began, where it was, and how fast it moves.
const SHOWN: [&str; 3] = ["since", "progress", "speed"];
/// The engine sheet's size in pixels.
const SHEET: f32 = 128.0;

const ENGINES: [(&str, Kind); 3] = [
    ("engine_steam_hobby", Kind::Hobby),
    ("engine_steam_low", Kind::Low),
    ("engine_steam_high", Kind::High),
];
const HOBBY_WATER_CAPACITY: u32 = 4_000;
const CROWBAR: &str = "rustyrails:crowbar";
const TURBINE_CAPACITY: u32 = 4_000;
const TANK_STEAM: usize = 0;
/// The rotor's durability (`RustyRailsPartItems`: `setMaxDamage(30000)`); a stack of one breaks at it.
const ROTOR_MAX_DAMAGE: u32 = 30_000;
const TANK_WATER: usize = 1;

/// The side the output faces: the `facing` property, up when unset.
fn facing(game: &Game, pos: [i32; 3]) -> Direction {
    game.native_block_property(pos, "facing")
        .as_deref()
        .and_then(side_named)
        .unwrap_or(Direction::Up)
}

fn side_named(name: &str) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|side| format!("{side:?}").eq_ignore_ascii_case(name))
}

/// Turns the output to the next side, in order, that holds a power receiver.
fn turn(game: &mut Game, pos: [i32; 3]) {
    let order = Direction::ALL;
    let from = facing(game, pos);
    let start = order.iter().position(|&side| side == from).unwrap_or(0);
    for step in 1..=order.len() {
        let side = order[(start + step) % order.len()];
        if power::receiver(game, pos, side).is_some() {
            let name = format!("{side:?}").to_lowercase();
            game.native_set_block_property(pos, "facing", &name);
            return;
        }
    }
}

fn tick_engine(kind: Kind, game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let stats = kind.stats();
    let steam_cap = stats.steam_cap as u32;
    // `TileEngine#onBlockPlacedBy`: a new engine turns to the first powered side after up.
    if machine::load::<Engine>(&entity.nbt).is_none() {
        turn(game, pos);
    }
    let mut state = machine::load::<Engine>(&entity.nbt).unwrap_or_default();
    let water_before = state.water;
    state.steam = boilers::reconcile(&entity.nbt, TANK_STEAM, steam_cap, state.steam);
    if kind == Kind::Hobby {
        state.water =
            boilers::reconcile(&entity.nbt, TANK_WATER, HOBBY_WATER_CAPACITY, state.water);
    }
    // Water that arrived in an empty hobby at 300 heat or more blows it up (blast 2.0).
    let explode =
        kind == Kind::Hobby && water_before <= 0.0 && state.water >= 1.0 && state.heat >= 300.0;
    if explode {
        state.water = 0.0;
    }

    let receiver = power::receiver(game, pos, facing(game, pos));
    let sink = receiver
        .as_ref()
        .map(|r| r.store(game.host))
        .map(|store| Sink {
            min: store.min_in as f32,
            max: store.max_in as f32,
        });
    let powered = game.native_neighbor_signal(pos) > 0;

    let mut slots = machines::piles(game, &entity.items);
    let before = slots.clone();
    let bucket = machines::stack_size(game, boilers::BUCKET);
    // `TileEngineSteamHobby#processContainers` every 8 ticks: the water containers in slot 1 fill the tank.
    if kind == Kind::Hobby && game.game_time() % 8 == 0 {
        let mut fluid = WATER.to_string();
        boilers::process_containers(
            &mut slots,
            (1, 2),
            (&mut fluid, &mut state.water),
            HOBBY_WATER_CAPACITY as f32,
            |liquid| liquid == WATER,
            &|id| machines::stack_size(game, id),
        );
    }
    let tick = {
        let mut fuel = || {
            if kind == Kind::Hobby {
                boilers::take_fuel(game, &mut slots, 0..1, &|_| bucket)
            } else {
                None
            }
        };
        state.tick(kind, powered, sink, &mut fuel)
    };
    if let Some(receiver) = receiver.filter(|_| tick.handed > 0.0) {
        receiver.receive(game.host, tick.handed.into());
    }
    if explode {
        boilers::burst(game, pos, 2.0);
    }
    machines::write_back(game, &before, &slots, &mut entity.items);

    // The blockstates have no overheat variant: an overheating engine shows red.
    let name = format!("{:?}", tick.stage).to_lowercase();
    let stage = if name == "overheat" {
        "red"
    } else {
        name.as_str()
    };
    game.native_set_block_property(pos, "stage", stage);

    let mut tanks = vec![(STEAM, state.steam, steam_cap)];
    let mut data = vec![
        fluid_id(STEAM),
        machines::height(state.steam, steam_cap, 47.0),
    ];
    if kind == Kind::Hobby {
        tanks.push((WATER, state.water, HOBBY_WATER_CAPACITY));
        data.push(fluid_id(WATER));
        data.push(machines::height(state.water, HOBBY_WATER_CAPACITY, 47.0));
    }
    boilers::write_tanks(&mut entity.nbt, &tanks);
    machine::store(&mut entity.nbt, &state);

    let energy = (state.energy / stats.max_energy * 43.0).clamp(0.0, 43.0) as i32;
    let tenths = (state.average * 10.0).round() as i32;
    if kind == Kind::Hobby {
        let heat = (state.heat / 500.0 * 43.0).clamp(0.0, 43.0) as i32;
        data.extend([heat, energy, if state.burning { 12 } else { 0 }, tenths]);
    } else {
        data.extend([energy, tenths]);
    }
    entity.data = data;
    entity
        .nbt
        .insert(SHOWN[0].into(), Tag::Long(game.game_time()));
    entity
        .nbt
        .insert(SHOWN[1].into(), Tag::Float(state.stroke.to_bits()));
    entity
        .nbt
        .insert(SHOWN[2].into(), Tag::Float(tick.speed.to_bits()));
    if state.stroke > 0.0 || tick.handed > 0.0 {
        game.sync(pos);
    }
}

fn sheet_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Hobby => "steam_hobby",
        Kind::Low => "steam_low",
        Kind::High => "steam_high",
    }
}

/// The frame and the piston, moved with the stroke (`RenderPneumaticEngine#render`). The block's model
/// is the base and the trunk. Pixels are on the 128 sheet.
fn draw_engine(kind: Kind, nbt: &Compound, front: &str, draw: &mut dyn BlockEntityDrawContext) {
    const WHITE: u32 = 0x00FF_FFFF;
    let float = |key: &str| match nbt.get(&key.into()) {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        _ => 0.0,
    };
    let since = match nbt.get(&SHOWN[0].into()) {
        Some(Tag::Long(since)) => *since,
        _ => 0,
    };
    let age = (draw.game_time() - since) as f32 + draw.partial();
    let progress = (float(SHOWN[1]) + age.max(0.0) * float(SHOWN[2])).min(1.0);
    // `RenderPneumaticEngine#render`: up and back down over the stroke, 7.99 pixels at most.
    let step = if progress > 0.5 {
        7.99 - (progress - 0.5) * 2.0 * 7.99
    } else {
        progress * 2.0 * 7.99
    };
    let sprite = format!("rustyrails:block/engine_{}", sheet_name(kind));
    let frame = [
        ModelBox::new([2.0, 4.0, 2.0], [12.0, 4.0, 12.0], [65.0, 1.0]),
        ModelBox::new([5.0, 4.0, 0.0], [6.0, 4.0, 16.0], [1.0, 23.0]),
        ModelBox::new([0.0, 4.0, 5.0], [16.0, 4.0, 6.0], [1.0, 45.0]),
    ];
    let piston = [
        ModelBox::new([3.0, 4.0, 3.0], [10.0, 2.0, 10.0], [32.0, 24.0]),
        ModelBox::new([1.0, 4.0, 7.0], [1.0, 2.0, 2.0], [32.0, 24.0]),
        ModelBox::new([7.0, 4.0, 1.0], [2.0, 2.0, 1.0], [32.0, 24.0]),
        ModelBox::new([14.0, 4.0, 7.0], [1.0, 2.0, 2.0], [32.0, 24.0]),
        ModelBox::new([7.0, 4.0, 14.0], [2.0, 2.0, 1.0], [32.0, 24.0]),
    ];
    draw.push();
    let (axis, degrees) = lay(front);
    draw.rotate_about(axis, degrees, [0.5; 3]);
    let mut show = |part: ModelBox, up: f32| {
        let [x, y, z] = part.at;
        let part = ModelBox {
            at: [x, y + up, z],
            texture: [SHEET, SHEET],
            ..part
        };
        for (corners, uv) in part.quads() {
            draw.quad(&sprite, corners, uv, WHITE);
        }
    };
    for part in frame {
        show(part, step);
    }
    // The piston is drawn again every 2 pixels up to the frame, from just under its rest place.
    let mut k = 0.0;
    while k * 2.0 <= step + 2.0 {
        for part in piston {
            show(part, k * 2.0 - 0.16);
        }
        k += 1.0;
    }
    draw.pop();
}

/// Hands EU to the machines on the box's faces, up to 100 a tick, and returns the energy it costs: 64 per
/// 100 EU (`TileSteamTurbine#g`, `IC2Plugin.emitEnergy(this, 100)`). Only when the turbine holds energy.
fn push_eu(game: &mut Game, faces: &[([i32; 3], Direction)]) -> f32 {
    let mut left = 100;
    for &(at, side) in faces {
        if left <= 0 {
            break;
        }
        let [dx, dy, dz] = side.offset();
        let neighbour = [at[0] + dx, at[1] + dy, at[2] + dz];
        let Some(tile) = eu::tile(game, neighbour, side.opposite()) else {
            continue;
        };
        if !tile.takes(game.host) {
            continue;
        }
        let packet = left.min(tile.demand(game.host).max(0));
        if packet <= 0 {
            continue;
        }
        left -= packet - tile.inject(game.host, packet);
    }
    (100 - left) as f32 / 100.0 * 64.0
}

fn tick_turbine(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let Some(link) = structures::own(&entity.nbt).filter(|link| link.master == pos) else {
        return;
    };
    let mut turbine = machine::load::<Turbine>(&entity.nbt).unwrap_or_default();
    let mut slots = machines::piles(game, &entity.items);
    if slots.is_empty() {
        slots.push(None);
    }
    let before = slots.clone();
    // The turbine's steam and water are whole mB (its rules take and add whole amounts), so the tanks are read as they are.
    let mut steam = machine::tank(&entity.nbt, TANK_STEAM, TURBINE_CAPACITY).amount_mb() as f32;
    let mut water = machine::tank(&entity.nbt, TANK_WATER, TURBINE_CAPACITY).amount_mb() as f32;
    let out = {
        let mut world = machines::Asked(&mut *game);
        turbine.tick(&mut slots[0], &mut steam, &mut water, &mut world)
    };
    machines::write_back(game, &before, &slots, &mut entity.items);
    // `damageItem(rotor, 1)`: at the maximum the one rotor is gone.
    if out.rotor_damage {
        let broke = match entity.items.get_mut(0).and_then(|slot| slot.as_mut()) {
            Some(rotor) => {
                rotor.set_damage(rotor.damage() + 1);
                rotor.damage() >= ROTOR_MAX_DAMAGE
            }
            None => false,
        };
        if broke {
            entity.items[0] = None;
        }
    }

    if turbine.energy > 0.0 {
        let faces = boilers::faces_outside(game, &link, "rustyrails:turbine");
        turbine.energy = (turbine.energy - push_eu(game, &faces)).max(0.0);
    }

    boilers::write_tanks(
        &mut entity.nbt,
        &[
            (STEAM, steam, TURBINE_CAPACITY),
            (WATER, water, TURBINE_CAPACITY),
        ],
    );
    machine::store(&mut entity.nbt, &turbine);
    entity.data = vec![turbine.output.round() as i32];
}

pub struct EngineBlock(Kind);

#[mod_api::horizon_part]
impl BlockPart for EngineBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
        Flow::Continue
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        // The client clicks once more with the other hand after a block answered.
        if click.hand != Hand::Main {
            return None;
        }
        let held = click.stack?;
        if Game::new(host)?.item_id(held.item()) == CROWBAR {
            turn(&mut Game::new(host)?, click.pos);
            return Some(InteractionResult::Success);
        }
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        // A hobby engine takes a held container into its water tank (`TileEngineSteamHobby#blockActivated`).
        if self.0 == Kind::Hobby
            && interact_with_fluid_handler(
                host,
                player,
                click.hand,
                level,
                click.pos,
                Some(face(Direction::Up)),
            )
        {
            return Some(InteractionResult::Success);
        }
        open(host, level, click.player, click.pos)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        open(host, level, event.click.player, event.click.pos)
    }
}

/// `TileMachineBase#blockActivated`: the screen opens unless the player sneaks.
fn open(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: u128,
    pos: [i32; 3],
) -> Option<InteractionResult> {
    let mut game = Game::at(host, level).with_player(player, None);
    if game.is_sneaking() {
        return None;
    }
    let player = game.host.player(player)?;
    game.open_menu(pos, player)
        .then_some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl BlockEntityPart for EngineBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        for key in SHOWN {
            sent.insert(key.into(), event.entity.nbt.get(&key.into())?.clone());
        }
        Some(sent)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let state = host.block_state_string(event.state);
        let front = state.as_deref().and_then(|s| {
            Some(
                s.split_once("facing=")?
                    .1
                    .split([',', ']'])
                    .next()?
                    .to_string(),
            )
        });
        draw_engine(
            self.0,
            &event.entity.nbt,
            front.as_deref().unwrap_or("up"),
            event.draw,
        );
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let kind = self.0;
        machines::ticked(host, event, move |game, pos, entity| {
            tick_engine(kind, game, pos, entity)
        });
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let name = match self.0 {
            Kind::Hobby => "engine_steam_hobby",
            Kind::Low => "engine_steam_low",
            Kind::High => "engine_steam_high",
        };
        screens::sheet(name).map(screens::screen)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let name = match self.0 {
            Kind::Hobby => "engine_steam_hobby",
            Kind::Low => "engine_steam_low",
            Kind::High => "engine_steam_high",
        };
        if let Some(sheet) = screens::sheet(name) {
            screens::draw(sheet, event);
        }
    }
}

/// The turbine block: the rotor in slot 0, steam in tank 0, water in tank 1.
pub struct TurbineBlock;

#[mod_api::horizon_part]
impl BlockPart for TurbineBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        owner::placed(host, event);
    }

    fn on_place(&self, _: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
        Flow::Continue
    }

    fn neighbor_changed(&self, _: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let BlockPos { x, y, z } = event.pos;
        machines::changed(event.dimension, [x, y, z]);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::click(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        structures::open_empty(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TurbineBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        machines::ticked(host, event, tick_turbine);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        screens::sheet("turbine").map(screens::screen)
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if let Some(sheet) = screens::sheet("turbine") {
            screens::draw(sheet, event);
        }
    }
}

fn all_slots(_: Option<mod_api::Direction>) -> &'static [usize] {
    &[0]
}

/// Steam in the steam tank; the water tank gives out from the bottom only (`TileSteamTurbine#getTank`).
fn turbine_tanks(side: Option<mod_api::Direction>) -> (&'static [usize], bool) {
    match side {
        Some(mod_api::Direction::Down) => (&[TANK_WATER], true),
        _ => (&[TANK_STEAM], false),
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in ENGINES {
        let block = r.block_key(&super::id(name));
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        if let Err(error) = r.block_entity_part(&entity, EngineBlock(kind)) {
            log::error!("rustyrails:{name}: {error:?}");
        }
        let mut own = ModFluidTanks::default();
        let hobby = kind == Kind::Hobby;
        own.tanks = if hobby {
            vec![kind.stats().steam_cap as i32, HOBBY_WATER_CAPACITY as i32]
        } else {
            vec![kind.stats().steam_cap as i32]
        };
        own.inputs = if hobby { vec![0, 1] } else { vec![0] };
        own.outputs = vec![];
        own.filters = if hobby {
            vec![vec![STEAM.into()], vec![WATER.into()]]
        } else {
            vec![vec![STEAM.into()]]
        };
        let count = own.tanks.len();
        own.faces = std::array::from_fn(|_| (0..count).collect());
        r.block_fluids(&block, own);
        if let Some(sheet) = screens::sheet(name) {
            screens::container(r, name, sheet, [&[], &[], &[]]);
        }
    }

    let block = r.block_key(&super::id("turbine"));
    let entity = r.block_entity_type("turbine").blocks(&["turbine"]).build();
    if let Err(error) = r.block_entity_part(&entity, TurbineBlock) {
        log::error!("rustyrails:turbine: {error:?}");
    }
    // Cables join the turbine by this; it takes nothing, so no network gives it EU.
    r.block_entity_capability(&eu::EU, &entity, |_, _| {
        Some(Box::new(super::loaders::Source))
    });
    let mut own = ModFluidTanks::default();
    own.tanks = vec![TURBINE_CAPACITY as i32, TURBINE_CAPACITY as i32];
    own.inputs = vec![TANK_STEAM];
    own.outputs = vec![TANK_WATER];
    own.filters = vec![vec![STEAM.into()], vec![WATER.into()]];
    own.faces = std::array::from_fn(|_| vec![0, 1]);
    r.block_fluids(&block, own);
    r.block_entity_capability_before_game(&FLUIDS, &entity, |host, at| {
        let mut game = Game::at(&mut *host, at.level);
        let held = structures::master(&mut game, at.pos)?;
        if held.master == at.pos {
            return None;
        }
        let (allowed, drain) = turbine_tanks(at.side);
        let own = at.level.capability(host, &FLUIDS, held.master, at.side)?;
        let cap = TURBINE_CAPACITY;
        Some(Box::new(Room {
            own,
            allowed,
            limits: vec![cap, cap],
            drain,
        }))
    });
    structures::offer_items(r, &entity, all_slots);
    if let Some(sheet) = screens::sheet("turbine") {
        screens::container(r, "turbine", sheet, [&[0], &[0], &[0]]);
    }
}
