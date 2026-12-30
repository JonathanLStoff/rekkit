//! The maps of the world in its files and on their way to the players (`MapDataManager`).
//!
//! The server keeps every record and tells all players every eleventh tick which ones changed; a
//! client asks for those, and for one whose item it shows. What is drawn from a map reads [`copy`].

use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::maps::data::{Asked, Copies, Files, Maps, ids_from_bytes, ids_to_bytes};
use ox::maps::data::{map_from_bytes, map_to_bytes};
use ox::maps::record::{Record, State};

/// Server to all: the numbers of the maps that changed.
const CHANGED: &str = "openblocks:maps_changed";
/// Client to server: the numbers of the maps it wants.
const ASK: &str = "openblocks:maps_ask";
/// Server to the one who asked: one map.
const MAP: &str = "openblocks:map";
/// Maps a player gets in one tick.
const IN_A_TICK: usize = 8;
/// Missing maps with lower numbers are asked for by lists of all items there are.
const COMMON: u32 = 16;

static MAPS: LazyLock<Mutex<Maps>> = LazyLock::new(Mutex::default);
static ASKED: LazyLock<Mutex<Asked>> = LazyLock::new(Mutex::default);
/// This client's own.
static COPIES: LazyLock<Mutex<Copies>> = LazyLock::new(Mutex::default);

fn lock<T>(of: &'static Mutex<T>) -> MutexGuard<'static, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let mut add = |id: &str, direction, server, client| {
        let declaration = PayloadDeclaration::new(
            PayloadId(id.into()),
            "1".into(),
            PayloadProtocol::Play,
            direction,
            true,
            HandlerThread::Main,
        );
        r.add_payload(declaration, server, client);
    };
    add(ASK, PayloadDirection::ToServer, Some(Arc::new(Ask)), None);
    add(
        CHANGED,
        PayloadDirection::ToClient,
        None,
        Some(Arc::new(Changed)),
    );
    add(MAP, PayloadDirection::ToClient, None, Some(Arc::new(Map)));
}

// ---- the server's maps -----------------------------------------------------

struct World<'a>(&'a dyn ConfigFiles);

impl Files for World<'_> {
    fn read(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        let path = ConfigPath::new(name).map_err(|error| error.to_string())?;
        match self.0.read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(ConfigFileError::NotFound) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    fn write(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let path = ConfigPath::new(name).map_err(|error| error.to_string())?;
        self.0
            .write(&path, bytes)
            .map_err(|error| error.to_string())
    }
}

fn with_maps<R>(host: &dyn ServerHost, act: impl FnOnce(&mut Maps, &World<'_>) -> R) -> R {
    let mut maps = lock(&MAPS);
    let answer = act(&mut maps, &World(host.world_data_files()));
    let problems = maps.problems();
    drop(maps);
    for problem in problems {
        log::error!("{problem}");
    }
    answer
}

/// The record of a map. `id` is what `items::id_of` gives.
pub fn get(host: &dyn ServerHost, id: Option<u32>) -> State<Arc<Record>> {
    with_maps(host, |maps, files| maps.get(files, id))
}

/// A new map: its number. None if there can be no more.
pub fn create(host: &dyn ServerHost, scale: u8) -> Option<u32> {
    with_maps(host, |maps, files| maps.create(files, scale))
}

/// Changes a record, making one that is missing, and marks it for the files and the players.
/// False if there can be no such map.
pub fn edit(host: &dyn ServerHost, id: u32, change: impl FnOnce(&mut Record)) -> bool {
    with_maps(host, |maps, files| maps.edit(files, id, change))
}

/// The scale of a map there is, where no host is at hand. A client of another computer's world
/// knows none.
pub fn scale(id: u32) -> Option<u8> {
    lock(&MAPS).scale(id)
}

pub fn server_started(host: &dyn ServerHost) {
    with_maps(host, |maps, files| maps.open(files));
}

/// Before the chunks and the players: no item is saved with a map that is not.
pub fn save(host: &dyn ServerHost) {
    with_maps(host, |maps, files| maps.save(files));
}

pub fn server_stopped(host: &dyn ServerHost) {
    save(host);
    *lock(&MAPS) = Maps::default();
    *lock(&ASKED) = Asked::default();
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let changed = lock(&MAPS).tick();
    if !changed.is_empty() {
        let players = host.players().server_players();
        let bytes = PayloadBytes(ids_to_bytes(&changed));
        for sent in host.send_payload_to_players(&players, &PayloadId(CHANGED.into()), bytes) {
            if let Err(error) = sent {
                log::debug!("{CHANGED}: {error:?}");
            }
        }
    }
    let asked = lock(&ASKED).take(IN_A_TICK);
    for (uuid, ids) in asked {
        if let Some(player) = host.player(uuid) {
            answer(host, player, &ids);
        }
    }
}

/// `onMapDataRequest`: every map there is; the others are left out.
fn answer(host: &mut dyn ServerHost, player: PlayerRef, ids: &[u32]) {
    let mut missing = Vec::new();
    for id in ids {
        let State::Valid(record) = get(&*host, Some(*id)) else {
            missing.push(*id);
            continue;
        };
        let bytes = PayloadBytes(map_to_bytes(*id, &record));
        match player.send_payload(host, &PayloadId(MAP.into()), bytes) {
            Ok(_) => {}
            Err(PayloadSendError::Backpressure) => lock(&ASKED).add(player.uuid(), [*id]),
            Err(error) => log::debug!("the height map {id} is not sent: {error:?}"),
        }
    }
    let always = settings().cartographer.report_invalid_request;
    if !missing.is_empty() && (always || missing.iter().any(|id| *id >= COMMON)) {
        let name = player.name(&*host).unwrap_or_default();
        log::info!("Player {name} asked for non-existent maps {missing:?}");
    }
}

struct Ask;

impl IPayloadHandler for Ask {
    fn handle(
        &self,
        payload: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        // The player may be gone by now.
        if let Ok(player) = context.player() {
            lock(&ASKED).add(player.uuid(), ids_from_bytes(&payload.0));
        }
        Ok(())
    }
}

// ---- this client's copies --------------------------------------------------

/// What this client knows of a map. The record is another object after every change.
#[expect(dead_code, reason = "the cartographer's drawing reads it")]
pub fn copy(id: Option<u32>) -> State<Arc<Record>> {
    lock(&COPIES).get(id)
}

/// The same, and a map that is not here is asked for, once.
pub fn copy_or_ask(id: Option<u32>) -> State<Arc<Record>> {
    lock(&COPIES).get_or_ask(id)
}

struct Changed;

impl IPayloadHandler for Changed {
    fn handle(
        &self,
        payload: PayloadBytes,
        _: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        lock(&COPIES).changed(ids_from_bytes(&payload.0));
        Ok(())
    }
}

struct Map;

impl IPayloadHandler for Map {
    fn handle(
        &self,
        payload: PayloadBytes,
        _: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        match map_from_bytes(&payload.0) {
            Some((id, record)) => lock(&COPIES).arrived(id, record),
            None => log::warn!("a height map came damaged"),
        }
        Ok(())
    }
}

pub fn client_tick_post(host: &dyn ClientHost) {
    let ids = lock(&COPIES).questions();
    if ids.is_empty() {
        return;
    }
    let bytes = PayloadBytes(ids_to_bytes(&ids));
    match host.queue_payload_to_server(&PayloadId(ASK.into()), bytes) {
        Ok(_) => {}
        Err(PayloadSendError::Backpressure) => lock(&COPIES).changed(ids),
        Err(error) => log::debug!("{ASK}: {error:?}"),
    }
}

pub fn left_the_world() {
    *lock(&COPIES) = Copies::default();
}
