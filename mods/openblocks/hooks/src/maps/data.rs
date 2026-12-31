use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::maps::data::{Asked, Copies, Files, Maps, ids_from_bytes, ids_to_bytes};
use ox::maps::data::{map_from_bytes, map_to_bytes};
use ox::maps::record::{Record, State};

const CHANGED: &str = "openblocks:maps_changed";
const ASK: &str = "openblocks:maps_ask";
const MAP: &str = "openblocks:map";
const IN_A_TICK: usize = 8;
const COMMON: u32 = 16;

static MAPS: LazyLock<Mutex<Maps>> = LazyLock::new(Mutex::default);
static ASKED: LazyLock<Mutex<Asked>> = LazyLock::new(Mutex::default);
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

pub fn get(host: &dyn ServerHost, id: Option<u32>) -> State<Arc<Record>> {
    with_maps(host, |maps, files| maps.get(files, id))
}

pub fn create(host: &dyn ServerHost, scale: u8) -> Option<u32> {
    with_maps(host, |maps, files| maps.create(files, scale))
}

pub fn edit(host: &dyn ServerHost, id: u32, change: impl FnOnce(&mut Record)) -> bool {
    with_maps(host, |maps, files| maps.edit(files, id, change))
}

pub fn scale(id: u32) -> Option<u8> {
    lock(&MAPS).scale(id)
}

pub fn server_started(host: &dyn ServerHost) {
    with_maps(host, |maps, files| maps.open(files));
}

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
        if let Ok(player) = context.player() {
            lock(&ASKED).add(player.uuid(), ids_from_bytes(&payload.0));
        }
        Ok(())
    }
}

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
