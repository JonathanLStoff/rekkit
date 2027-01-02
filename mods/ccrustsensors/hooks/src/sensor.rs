use mod_api::*;
use rekkit_hooks::Game;
use sensors::calls::{self, Member, Value};
use sensors::cards::{CARDS, Card};
use sensors::modules;
use sensors::network::{Kind, Spot};
use sensors::reading::Reader;
use sensors::sensor::{Aims, SENSOR_ID, Sensor, accepts};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

use crate::reading::Surroundings;
use crate::{blocks, network, sensor_screen, settings};

const SLOTS: usize = 2;

const REACH: f64 = 64.0;

const DIMENSION: &str = "dimension";

const TARGET_LIMIT: usize = 256;

#[derive(PayloadCodec, Clone, Copy, PartialEq)]
pub struct Place {
    x: i32,
    y: i32,
    z: i32,
}

impl From<[i32; 3]> for Place {
    fn from([x, y, z]: [i32; 3]) -> Self {
        Self { x, y, z }
    }
}

#[derive(PayloadCodec)]
pub struct Asked {
    pub place: Place,
    pub what: Ask,
}

#[derive(PayloadCodec)]
pub enum Ask {
    Open,

    Name(String),

    Probe(u8),

    Target(String),
}

#[derive(PayloadCodec)]
pub struct Told {
    pub place: Place,
    pub what: Tell,
}

#[derive(PayloadCodec)]
pub enum Tell {
    Name(String),

    Targets { probe: u8, found: Vec<String> },

    Reading { target: String, rows: Vec<String> },
}

static TO_SERVER: OnceLock<ToServer<Asked>> = OnceLock::new();
static TO_CLIENT: OnceLock<ToClient<Told>> = OnceLock::new();

struct Seat {
    level: LevelRef,
    pos: [i32; 3],
    open: bool,
}

type Opened = HashMap<u128, Seat>;

static OPENED: Mutex<Option<Opened>> = Mutex::new(None);

static AIMS: LazyLock<Mutex<Aims>> = LazyLock::new(Mutex::default);

static KEYS: OnceLock<Vec<(ItemKey, &Card)>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, _: &RegistrationContext) {
    let keys = CARDS.iter().map(|card| (r.item_key(card.id), card));
    let _ = KEYS.set(keys.collect());

    container(r, "remote_sensor", SLOTS, RemoteSensor);

    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let id = |name: &str| PayloadId(format!("{}:{name}", sensors::MOD_ID));
    let to_server = version.play_to_server_typed::<Asked>(id("sensor_ask"), |asked, context| {
        let player = context.player().map_err(|error| format!("{error:?}"))?;
        let host = context
            .server_host()
            .map_err(|error| format!("{error:?}"))?;

        if let Some(what) = answer(host, player.uuid(), &asked)
            && let (Some(to_client), Some(player)) = (TO_CLIENT.get(), host.player(player.uuid()))
        {
            let place = asked.place;
            let _ = to_client.send(host, player, &Told { place, what });
        }
        Ok(())
    });
    let _ = TO_SERVER.set(to_server);
    let to_client = version.play_to_client_typed::<Told>(id("sensor_tell"), |told, _| {
        sensor_screen::told(&told);
        Ok(())
    });
    let _ = TO_CLIENT.set(to_client);
}

pub fn ask(host: &mut dyn ClientHost, asked: &Asked) {
    if let Some(to_server) = TO_SERVER.get() {
        let _ = to_server.send(host, asked);
    }
}

pub fn aims() -> MutexGuard<'static, Aims> {
    AIMS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn opened() -> MutexGuard<'static, Option<Opened>> {
    OPENED.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn server_stopped() {
    *opened() = None;
    *aims() = Aims::default();
}

pub fn menu_opened(host: &dyn ServerHost, event: &PlayerContainerOpenEvent<'_>) {
    if event.menu != SENSOR_ID {
        return;
    }
    let level = host.level(event.dimension);
    if let (Some(level), Some(pos)) = (level, event.pos) {
        let open = true;
        let seat = Seat { level, pos, open };
        opened().get_or_insert_default().insert(event.player, seat);
    }
}

pub fn menu_closed(player: u128) {
    if let Some(seat) = opened().as_mut().and_then(|seats| seats.get_mut(&player)) {
        seat.open = false;
    }
}

fn seat(player: u128, asked: &Asked) -> Option<(LevelRef, [i32; 3])> {
    let mut opened = opened();
    let seats = opened.as_mut()?;
    let seat = seats
        .get(&player)
        .filter(|seat| asked.place == seat.pos.into())?;
    let (level, pos, open) = (seat.level, seat.pos, seat.open);
    if open {
        return Some((level, pos));
    }
    seats.remove(&player);
    matches!(asked.what, Ask::Name(_)).then_some((level, pos))
}

fn answer(host: &mut dyn ServerHost, player: u128, asked: &Asked) -> Option<Tell> {
    let (level, pos) = seat(player, asked)?;
    let mut game = Game::at(&mut *host, level);
    if !game.is_loaded(pos) || game.native_block(pos) != SENSOR_ID {
        return None;
    }
    let mut change = |change: &dyn Fn(&mut Sensor) -> bool| {
        game.native_with_mod_block_entity(pos, |entity| {
            let mut sensor = load(&entity.nbt);
            change(&mut sensor).then(|| {
                save(&mut entity.nbt, &sensor);
                sensor
            })
        })
        .flatten()
    };

    match &asked.what {
        Ask::Open => {
            let sensor = change(&|_| true)?;
            Some(Tell::Name(sensor.name().to_owned()))
        }
        Ask::Name(name) => {
            change(&|sensor| sensor.rename(name));
            None
        }
        Ask::Probe(probe) => {
            let index = usize::from(*probe);
            let sensor = change(&|sensor| sensor.choose_probe(index, probes(sensor.module())))?;
            let found = call(
                host,
                level,
                pos,
                sensor,
                "getAvailableTargets",
                Value::Num(f64::from(*probe)),
            );
            Some(Tell::Targets {
                probe: *probe,
                found: found.iter().map(shown).collect(),
            })
        }
        Ask::Target(target) => {
            if target.len() > TARGET_LIMIT {
                return None;
            }
            let sensor = change(&|_| true)?;
            let text = Value::Text(target.clone());
            call(host, level, pos, sensor.clone(), "setTarget", text);
            let read = call(host, level, pos, sensor, "getSensorReading", Value::Nil);
            Some(Tell::Reading {
                target: target.clone(),

                rows: read
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|[name, value]| format!("{}:{}", shown(name), shown(value)))
                    .collect(),
            })
        }
    }
}

fn probes(number: i32) -> usize {
    u8::try_from(number)
        .ok()
        .and_then(modules::module)
        .map_or(0, |module| module.names.len())
}

fn call(
    host: &mut dyn ServerHost,
    level: LevelRef,
    place: [i32; 3],
    sensor: Sensor,
    method: &str,
    value: Value,
) -> Vec<Value> {
    let mut args = vec![Value::Text(sensor.name().to_owned())];

    args.extend((value != Value::Nil).then_some(value));
    let mut members = [Member {
        dimension: level.dimension_id().to_owned(),
        place,
        sensor,
    }];
    run(host, method, &args, place, 0, &mut members)
}

pub fn run(
    host: &mut dyn ServerHost,
    method: &str,
    args: &[Value],
    place: [i32; 3],
    computers: usize,
    members: &mut [Member],
) -> Vec<Value> {
    let mut shared = aims().clone();
    let mut reader = Reader {
        world: &mut Surroundings { host },
        max_range: settings::max_sensor_range(),
    };
    let given = calls::call(
        method,
        args,
        place,
        computers,
        members,
        &mut shared,
        &mut reader,
    );
    *aims() = shared;
    given
}

fn shown(value: &Value) -> String {
    match value {
        Value::Nil => String::from("nil"),
        Value::Bool(flag) => flag.to_string(),

        Value::Num(number) if f64::from(*number as f32) == *number => (*number as f32).to_string(),
        Value::Num(number) => number.to_string(),
        Value::Text(text) => text.clone(),
    }
}

pub fn container<P: BlockEntityPart + MenuPart + Copy>(
    r: &mut dyn Registrar,
    name: &str,
    slots: usize,
    part: P,
) -> BlockEntityTypeKey {
    let id = format!("{}:{name}", sensors::MOD_ID);
    let entity = r.block_entity_type(name).blocks(&[name]).build();
    if let Err(error) = r.block_entity_part(&entity, part) {
        log::error!("{id}: {error:?}");
    }
    let all: Vec<usize> = (0..slots).collect();
    let block = r.block_key(&id);
    r.block_container(
        &block,
        ModContainer {
            slots,
            menu: Some(id.clone()),
            inputs: all.clone(),
            outputs: all.clone(),
            faces: std::array::from_fn(|_| all.clone()),
        },
    );
    r.menu_part(&id, part);
    entity
}

pub fn card_of(stack: &ItemStack) -> Option<&'static Card> {
    let item = stack.item();
    KEYS.get()?
        .iter()
        .find(|(key, _)| *key == item)
        .map(|(_, card)| *card)
}

pub fn key_of(card: &Card) -> Option<ItemKey> {
    let (key, _) = KEYS.get()?.iter().find(|(_, known)| *known == card)?;
    Some(*key)
}

fn fits(slot: usize, stack: &ItemStack) -> bool {
    card_of(stack).is_some_and(|card| accepts(slot, card.id, settings::module_enabled))
}

pub fn load(nbt: &Compound) -> Sensor {
    Sensor::load(|key| int(nbt, key), |key| text(nbt, key))
}

pub fn save(nbt: &mut Compound, sensor: &Sensor) {
    write(nbt, &sensor.ints(), &sensor.texts());
}

pub fn write(nbt: &mut Compound, ints: &[(&str, i32)], texts: &[(&str, &str)]) {
    for &(key, value) in ints {
        nbt.insert(key.into(), Tag::Int(value));
    }
    for &(key, value) in texts {
        nbt.insert(key.into(), Tag::String(value.into()));
    }
}

pub fn int(nbt: &Compound, key: &str) -> Option<i32> {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

pub fn text(nbt: &Compound, key: &str) -> Option<String> {
    match nbt.get(&key.into()) {
        Some(Tag::String(value)) => value.to_string().ok(),
        _ => None,
    }
}

pub fn enter(
    host: HostSide,
    event: &BlockEntityOnLoadEvent,
    kind: Kind,
    channel: impl FnOnce(&Compound) -> Option<u8>,
) {
    let HostSide::Server(host) = host else {
        return;
    };
    let spot = spot(event.level, event.pos);
    let channel = Game::at(host, event.level).native_with_mod_block_entity(event.pos, |saved| {
        let dimension = Tag::String(spot.dimension.as_str().into());
        saved.nbt.insert(DIMENSION.into(), dimension);
        channel(&saved.nbt)
    });
    network::network().join(kind, &spot, channel.flatten());
}

pub fn saved_spot(nbt: &Compound, place: [i32; 3]) -> Option<Spot> {
    let dimension = text(nbt, DIMENSION)?;
    Some(Spot { dimension, place })
}

pub fn spot(level: LevelRef, place: [i32; 3]) -> Spot {
    Spot {
        dimension: level.dimension_id().to_owned(),
        place,
    }
}

pub fn placer(host: &mut dyn ServerHost, event: &SetPlacedByEvent<'_>) -> Option<String> {
    let player = event.placer?.uuid(host)?;
    host.player(player)?.name(&*host)
}

#[derive(Clone, Copy)]
struct RemoteSensor;

#[mod_api::horizon_part]
impl BlockPart for RemoteSensor {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let Some(player) = placer(host, event) else {
            return;
        };
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| {
            let mut sensor = load(&entity.nbt);
            sensor.owner = Some(player);
            save(&mut entity.nbt, &sensor);
        });
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        blocks::use_item_on(host, event.click, blocks::Kind::Sensor)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        blocks::use_without_item(host, event.click, blocks::Kind::Sensor)
    }

    fn should_redstone_wire_connect_to(
        &self,
        _: &dyn LevelHost,
        event: &mut ShouldRedstoneWireConnectToEvent,
    ) {
        blocks::wire(event);
    }

    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        blocks::neighbor_changed(level, event);
    }
}

#[mod_api::horizon_part]
impl MenuPart for RemoteSensor {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = fits(event.slot, event.stack);
            event.max_stack = 1;
        }
    }

    fn menu_still_valid(&self, _: &dyn LoopContext, event: &mut MenuStillValidEvent<'_>) {
        event.valid = in_reach(event);
    }
}

pub fn in_reach(event: &MenuStillValidEvent<'_>) -> bool {
    let away: f64 = (0..3)
        .map(|axis| (event.eye[axis] - f64::from(event.pos[axis]) - 0.5).powi(2))
        .sum();
    away <= REACH
}

#[mod_api::horizon_part]
impl BlockEntityPart for RemoteSensor {
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let mut nbt = Compound::default();
        save(&mut nbt, &Sensor::default());
        Some(nbt)
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        enter(host, event, Kind::Sensor, |nbt| load(nbt).channel());
    }

    fn on_chunk_unloaded(&self, host: HostSide, event: &mut OnChunkUnloadedEvent<'_>) {
        if let HostSide::Server(_) = host
            && let Some(spot) = saved_spot(&event.entity.nbt, event.pos)
        {
            network::network().unload(Kind::Sensor, &spot);
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let place = [event.pos.x, event.pos.y, event.pos.z];
        if let Some(spot) = saved_spot(&event.entity.nbt, place) {
            network::network().leave(Kind::Sensor, &spot);
        }
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let Some(mut game) = Game::new(host) else {
            return;
        };
        let ejected = eject(&mut game, pos, &mut event.entity.items, |slot, card| {
            accepts(slot, card.id, |_| true)
        });
        let mut sensor = load(&event.entity.nbt);
        let card = |slot: usize| event.entity.items.get(slot)?.as_ref().and_then(card_of);
        if sensor.sync(card(0), card(1)) {
            save(&mut event.entity.nbt, &sensor);
            game.native_set_block_property(pos, "module", &sensor.module_state());
            game.native_set_block_property(pos, "channel", &sensor.channel_state());
            network::network().join(Kind::Sensor, &spot(game.level, pos), sensor.channel());
        } else if !ejected {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let slot = event.slot as usize;
        let empty = event.entity.items.get(slot).is_none_or(Option::is_none);
        Some(empty && fits(slot, event.stack))
    }

    fn menu_quick_move_v2(&self, _: &mut dyn ServerHost, _: &mut MenuQuickMoveV2Event<'_>) -> Flow {
        Flow::Cancel
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(sensor_screen::screen())
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        sensor_screen::draw(host, event);
    }
}

pub fn eject(
    game: &mut Game,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
    belongs: impl Fn(usize, &Card) -> bool,
) -> bool {
    let mut ejected = false;
    for (slot, there) in items.iter_mut().enumerate() {
        let Some(stack) = there.as_ref() else {
            continue;
        };
        let keep = card_of(stack).is_some_and(|card| belongs(slot, card));
        if keep && stack.count() == 1 {
            continue;
        }
        let Some(stack) = there.take() else {
            continue;
        };
        let out = if keep {
            *there = ItemResource::of(&stack).to_stack(1);
            stack.shrink(1)
        } else {
            Some(stack)
        };
        if let Some(out) = out {
            let _ = game.level.pop_resource(game.host, pos, out);
        }
        ejected = true;
    }
    ejected
}
