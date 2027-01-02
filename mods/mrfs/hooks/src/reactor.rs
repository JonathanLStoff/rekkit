use crate::machines;
use crate::network;
use crate::reactor_field;
use crate::reactor_screens::{self, Kind as ScreenKind, NO_REACTOR_MAX};
use mod_api::*;
use mrfs::reactor::{self as rules, CHANNELS, Want};
use rekkit_core::side::Direction as Side;
use rekkit_hooks::eu::{self, EuTile};
use rekkit_hooks::{Entity, Game, machine, probe};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

const COOLER: &str = "mrfs:reactor_cooler";
pub const IC2_REACTOR: &str = "inrustrialcraft_2:nuclear_reactor";
const MONITOR: &str = "mrfs:reactor_monitor";
const CLIENT: &str = "mrfs:reactor_monitor_client";
const FIELD: &str = "mrfs:reactor_field";
const CONNECTOR: &str = "mrfs:reactor_connector";
const COOLER_SLOTS: usize = 9;
const ONE_SLOT: usize = 1;
const MODE: &str = "mrfs:rc_mode";
const TARGET: &str = "mrfs:rc_target";
const TIMER: &str = "mrfs:rc_timer";
const CHANNEL_STATE: &str = "mrfs:rm_channels";
const COOLER_MAX: &str = "mrfs:rc_max";
const MONITOR_MAX: &str = "mrfs:rm_max";
const MONITOR_NAME: &str = "mrfs:rm_name";
const THRESHOLDS: &str = "mrfs:rm_thresholds";
const CLIENT_CHANNEL: &str = "mrfs:rmc_channel";
const CONNECTOR_ON: &str = "mrfs:rcn_on";
const CONNECTOR_TIMER: &str = "mrfs:rcn_timer";
const CONNECTOR_PERIOD: i64 = 10;
const DEFAULT_THRESHOLDS: [i64; 5] = [1000, 2000, 3000, 4000, 5000];
const WATER_CELL: &str = "inrustrialcraft_2:water_cell";
const LAVA_CELL: &str = "inrustrialcraft_2:lava_cell";
const ICE: &str = "minecraft:ice";

static SIGNALS: Mutex<Option<HashMap<[i32; 3], [bool; CHANNELS]>>> = Mutex::new(None);
static MONITORS: Mutex<Option<HashMap<i32, [i32; 3]>>> = Mutex::new(None);
static CLIENT_OUT: Mutex<Option<HashMap<[i32; 3], bool>>> = Mutex::new(None);

thread_local! {
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

struct Conductor {
    at: BlockSide,
}

impl EuTile for Conductor {
    fn takes(&self, _: &mut dyn ServerHost) -> bool {
        true
    }

    fn demand(&self, _: &mut dyn ServerHost) -> i32 {
        i32::MAX
    }

    fn inject(&self, host: &mut dyn ServerHost, packet: i32) -> i32 {
        if BUSY.with(Cell::get) {
            return packet;
        }
        BUSY.with(|busy| busy.set(true));
        let mut game = Game::at(host, self.at.level);
        let mut left = packet;
        for side in Side::ALL {
            if left <= 0 {
                break;
            }
            left -= eu::give(&mut game, self.at.pos, &[side], left);
        }
        BUSY.with(|busy| busy.set(false));
        left
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Cooler,
    Monitor,
    Client,
    Field,
    Connector,
}

impl Kind {
    fn slots(self) -> usize {
        match self {
            Kind::Cooler => COOLER_SLOTS,
            Kind::Monitor | Kind::Client | Kind::Field => ONE_SLOT,
            Kind::Connector => 0,
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (name, kind) in [
        (COOLER, Kind::Cooler),
        (MONITOR, Kind::Monitor),
        (CLIENT, Kind::Client),
        (FIELD, Kind::Field),
        (CONNECTOR, Kind::Connector),
    ] {
        let entity = r.block_entity_type(name).blocks(&[name]).build();
        let _ = r.block_entity_part(&entity, Part { kind });
        if let Kind::Connector = kind {
            r.block_entity_capability(&eu::EU, &entity, |_, at| Some(Box::new(Conductor { at })));
        }
        let slots = kind.slots();
        if slots == 0 {
            continue;
        }
        let block = r.block_key(name);
        let all = || (0..slots).collect::<Vec<_>>();
        r.block_container(
            &block,
            ModContainer {
                slots,
                menu: Some(name.into()),
                inputs: all(),
                outputs: all(),
                faces: std::array::from_fn(|_| all()),
            },
        );
    }
}

pub fn id(entity: &mut Entity) -> i32 {
    let known = machine::get::<i32>(&entity.nbt, network::ID).unwrap_or(0);
    if known != 0 {
        return known;
    }
    let fresh = network::id_of(entity);
    machine::put(&mut entity.nbt, network::ID, &fresh);
    fresh
}

pub fn card(game: &Game, items: &[Option<ItemStack>]) -> Option<i32> {
    let stack = items.first()?.as_ref().map(|s| game.stack(s))?;
    network::card_target(&stack)
}

fn coolant_worth(name: &str, want: Want) -> Option<i32> {
    match (want, name) {
        (Want::Cool, WATER_CELL) => Some(-i32::try_from(rules::WATER_COOLANT).unwrap_or(0)),
        (Want::Cool, ICE) => Some(-i32::try_from(rules::ICE_COOLANT).unwrap_or(0)),
        (Want::Heat, LAVA_CELL) => Some(i32::try_from(rules::LAVA_HEAT).unwrap_or(0)),
        _ => None,
    }
}

fn cooler(game: &mut Game, pos: [i32; 3], entity: &mut Entity, items: &mut [Option<ItemStack>]) {
    let mode = machine::get::<i64>(&entity.nbt, MODE).unwrap_or(rules::MODE_OFF);
    let timer = machine::get::<i64>(&entity.nbt, TIMER).unwrap_or(0) + 1;
    let reactor = probe::reactor(game, pos);
    let max = reactor
        .as_ref()
        .map_or(NO_REACTOR_MAX, |r| i64::from(r.max_heat));
    machine::put(&mut entity.nbt, COOLER_MAX, &max);
    let Some(reactor) = reactor else {
        machine::put(&mut entity.nbt, TIMER, &0i64);
        entity.data = vec![mode as i32, 0, 0, 0, 0];
        return;
    };
    let target = rules::clamp_target(machine::get::<i64>(&entity.nbt, TARGET).unwrap_or(0), max);
    let want = rules::want(mode, i64::from(reactor.heat), target);
    let mut heat = reactor.heat;
    if timer >= rules::COOLANT_TICKS as i64 && want != Want::Hold {
        machine::put(&mut entity.nbt, TIMER, &0i64);
        let found = items.iter().position(|slot| {
            slot.as_ref()
                .is_some_and(|st| coolant_worth(&game.item_id(st.item()), want).is_some())
        });
        if let Some(index) = found {
            let name = items[index]
                .as_ref()
                .map(|st| game.item_id(st.item()))
                .unwrap_or_default();
            let by = coolant_worth(&name, want).unwrap_or(0);
            let changed = probe::change_heat(game, pos, by);
            if changed != 0 {
                consume(&mut items[index]);
                heat = i32::try_from(i64::from(heat) + i64::from(changed)).unwrap_or(heat);
            }
        }
    } else {
        machine::put(&mut entity.nbt, TIMER, &timer);
    }
    entity.data = vec![mode as i32, target as i32, heat, reactor.max_heat, 1];
}

fn consume(slot: &mut Option<ItemStack>) {
    let Some(st) = slot.as_mut() else {
        return;
    };
    if st.count() <= 1 {
        *slot = None;
    } else {
        let _ = st.set_count(st.count() - 1);
    }
}

fn monitor(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let thresholds =
        machine::get::<[i64; 5]>(&entity.nbt, THRESHOLDS).unwrap_or(DEFAULT_THRESHOLDS);
    let reactor = probe::reactor(game, pos);
    let max = reactor
        .as_ref()
        .map_or(NO_REACTOR_MAX, |r| i64::from(r.max_heat));
    machine::put(&mut entity.nbt, MONITOR_MAX, &max);
    let channels: [bool; CHANNELS] = match reactor {
        Some(reactor) => rules::channels(reactor.running, i64::from(reactor.heat), thresholds),
        None => [false; CHANNELS],
    };
    let before = machine::get::<[bool; CHANNELS]>(&entity.nbt, CHANNEL_STATE);
    machine::put(&mut entity.nbt, CHANNEL_STATE, &channels);
    SIGNALS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(HashMap::new)
        .insert(pos, channels);
    let monitor_id = id(entity);
    if machine::get::<String>(&entity.nbt, MONITOR_NAME)
        .is_none_or(|name| name.starts_with("Monitor@"))
    {
        machine::put(
            &mut entity.nbt,
            MONITOR_NAME,
            &format!("Monitor@{monitor_id}"),
        );
    }
    MONITORS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(HashMap::new)
        .insert(monitor_id, pos);
    if before != Some(channels) {
        game.native_update_signal_neighbors(pos);
    }
    let mut data: Vec<i64> = channels.iter().map(|on| i64::from(*on)).collect();
    data.extend(thresholds);
    entity.data = data
        .iter()
        .map(|value| i32::try_from(*value).unwrap_or(i32::MAX))
        .collect();
}

fn client(game: &mut Game, pos: [i32; 3], entity: &mut Entity, items: &[Option<ItemStack>]) {
    let channel = usize::try_from(
        machine::get::<i64>(&entity.nbt, CLIENT_CHANNEL)
            .unwrap_or(0)
            .clamp(0, CHANNELS as i64 - 1),
    )
    .unwrap_or(0);
    let linked = card(game, items);
    let at = linked
        .and_then(|target| {
            MONITORS
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
                .and_then(|map| map.get(&target).copied())
        })
        .filter(|p| game.is_loaded(*p));
    let states = at
        .and_then(|p| {
            SIGNALS
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
                .and_then(|map| map.get(&p).copied())
        })
        .unwrap_or([false; CHANNELS]);
    let on = states[channel];
    let mask = states.iter().enumerate().fold(0, |bits, (index, state)| {
        bits | (i32::from(*state) << index)
    });
    let before = client_out(pos);
    CLIENT_OUT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert_with(HashMap::new)
        .insert(pos, on);
    if before != on {
        game.native_update_signal_neighbors(pos);
    }
    entity.data = vec![
        channel as i32,
        i32::from(linked.is_some()),
        i32::from(at.is_some()),
        i32::from(on),
        linked.unwrap_or(0),
        mask,
    ];
}

fn client_out(pos: [i32; 3]) -> bool {
    CLIENT_OUT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .is_some_and(|map| map.get(&pos).copied().unwrap_or(false))
}

fn connector(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let timer = machine::get::<i64>(&entity.nbt, CONNECTOR_TIMER).unwrap_or(0) + 1;
    if timer < CONNECTOR_PERIOD {
        machine::put(&mut entity.nbt, CONNECTOR_TIMER, &timer);
        return;
    }
    machine::put(&mut entity.nbt, CONNECTOR_TIMER, &0i64);
    let now = game.native_neighbor_signal(pos) > 0;
    let before = machine::get::<bool>(&entity.nbt, CONNECTOR_ON).unwrap_or(false);
    if rules::connector_flip(before, now) {
        machine::put(&mut entity.nbt, CONNECTOR_ON, &now);
        game.native_update_signal_neighbors(pos);
    }
}

pub fn monitor_power(pos: [i32; 3], face: usize) -> i32 {
    let on = SIGNALS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .and_then(|map| map.get(&pos).copied())
        .is_some_and(|channels| channels[face]);
    if on { 15 } else { 0 }
}

fn client_power(pos: [i32; 3]) -> i32 {
    if client_out(pos) { 15 } else { 0 }
}

struct Part {
    kind: Kind,
}

#[mod_api::horizon_part]
impl BlockPart for Part {
    fn can_survive(&self, level: &dyn LevelHost, _: &mut CanSurviveEvent) -> Option<bool> {
        level.block_state_id(IC2_REACTOR).is_none().then_some(false)
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        if matches!(self.kind, Kind::Connector) {
            return None;
        }
        let pitch = event.context.pitch;
        let facing = if pitch > 45.0 {
            "up"
        } else if pitch < -45.0 {
            "down"
        } else {
            crate::frame::horizontal(event.context.yaw)
        };
        Some(
            event
                .state
                .with(&level.block_states(), "facing", facing)
                .ok(),
        )
    }

    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = matches!(self.kind, Kind::Monitor | Kind::Client);
    }

    fn block_signal(&self, _: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        match self.kind {
            Kind::Monitor => {
                let Some(face) = Direction::ALL.iter().position(|side| *side == event.face) else {
                    return;
                };
                event.signal = monitor_power(pos, face);
            }
            Kind::Client => event.signal = client_power(pos),
            _ => {}
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Part {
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
        let mut items = std::mem::take(&mut event.entity.items);
        let mut entity = Entity::new(event.entity.id().to_string(), (*event.entity).clone());
        match self.kind {
            Kind::Cooler => cooler(&mut game, event.pos, &mut entity, &mut items),
            Kind::Monitor => monitor(&mut game, event.pos, &mut entity),
            Kind::Client => client(&mut game, event.pos, &mut entity, &items),
            Kind::Field => reactor_field::tick(&mut game, event.pos, &mut entity, &items),
            Kind::Connector => connector(&mut game, event.pos, &mut entity),
        }
        if *entity != *event.entity {
            *event.entity = (*entity).clone();
        }
        event.entity.items = items;
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let (height, slots): (f32, Vec<Option<[f32; 2]>>) = match self.kind {
            Kind::Cooler => (
                223.0,
                (0..COOLER_SLOTS)
                    .map(|i| Some([8.0 + 18.0 * i as f32, 113.0]))
                    .collect(),
            ),
            Kind::Monitor => (223.0, vec![Some([97.0, 120.0])]),
            Kind::Client => (223.0, vec![Some([97.0, 120.0])]),
            Kind::Field => (223.0, vec![Some([97.0, 120.0])]),
            Kind::Connector => return None,
        };
        Some(Screen {
            width: 176.0,
            height,
            slots,
            inventory_x: 8.0,
            inventory_y: 143.0,
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        if let Some(kind) = self.screen() {
            reactor_screens::draw(kind, event);
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if !machines::may_use(host, event) {
            return;
        }
        let Some(kind) = self.screen() else {
            return;
        };
        let entity = &mut *event.entity;
        reactor_screens::press_server(kind, event.context.id, &mut entity.nbt);
    }
}

impl Part {
    fn screen(&self) -> Option<ScreenKind> {
        match self.kind {
            Kind::Cooler => Some(ScreenKind::Cooler),
            Kind::Monitor => Some(ScreenKind::Monitor),
            Kind::Client => Some(ScreenKind::Client),
            Kind::Field => Some(ScreenKind::Field),
            Kind::Connector => None,
        }
    }
}
