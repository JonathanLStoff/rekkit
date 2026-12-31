use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::maps::hologram::{Hologram, planes};
use ox::maps::projector::is_active;
use ox::maps::record::Record;

use super::data;

const FORGOTTEN: u64 = 200;
const MOST: usize = 256;

pub struct Shown {
    pub planes: Hologram,
    pub name: String,
    pub look: RenderTypeRef,
}

struct Known {
    seen: u64,
    record: Option<Arc<Record>>,
    texture: Option<Identifier>,
    shown: Option<Arc<Shown>>,
}

#[derive(Default)]
struct Cache {
    ticks: u64,
    made: u64,
    known: HashMap<u32, Known>,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

fn cache() -> MutexGuard<'static, Cache> {
    CACHE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn see(map: i32) -> Option<Arc<Shown>> {
    let id = u32::try_from(map).ok().filter(|_| is_active(map))?;
    let mut cache = cache();
    let ticks = cache.ticks;
    if !cache.known.contains_key(&id) && cache.known.len() >= MOST {
        return None;
    }
    let known = cache.known.entry(id).or_insert(Known {
        seen: ticks,
        record: None,
        texture: None,
        shown: None,
    });
    known.seen = ticks;
    known.shown.clone()
}

pub fn client_tick_post(host: &mut dyn ClientHost) {
    let mut cache = cache();
    cache.ticks += 1;
    let Cache { ticks, made, known } = &mut *cache;
    known.retain(|id, known| {
        let stays = *ticks - known.seen < FORGOTTEN;
        if !stays {
            free(host, *id, known);
        }
        stays
    });
    for (id, known) in known {
        let Some(record) = data::copy_or_ask(Some(*id)).valid() else {
            continue;
        };
        if known
            .record
            .as_ref()
            .is_some_and(|last| Arc::ptr_eq(last, &record))
        {
            continue;
        }
        make(host, *id, known, &record, made);
        known.record = Some(record);
    }
}

fn make(host: &mut dyn ClientHost, id: u32, known: &mut Known, record: &Record, made: &mut u64) {
    let (planes, pixels) = planes(record, &host.map_palette());
    if planes.heights.is_empty() {
        free(host, id, known);
        return;
    }
    let [width, height] = planes.size();
    let done = match &known.texture {
        Some(texture) => host.update_dynamic_texture(texture, width, height, &pixels),
        None => {
            *made += 1;
            let Ok(texture) = Identifier::parse(&format!("openblocks:hologram/{made}")) else {
                return;
            };
            let done = host.create_dynamic_texture(&texture, width, height, &pixels);
            if done.is_ok() {
                known.texture = Some(texture);
            }
            done
        }
    };
    if let Err(error) = done {
        log::warn!("the height map {id} is not shown: {error:?}");
        free(host, id, known);
        return;
    }
    log::debug!(
        "the height map {id} is shown: {} planes, {:?}",
        planes.heights.len(),
        host.dynamic_texture_budget()
    );
    known.shown = known.texture.as_ref().map(|texture| {
        Arc::new(Shown {
            planes,
            name: texture.to_string(),
            look: host.render_assets().entity_translucent(texture),
        })
    });
}

fn free(host: &mut dyn ClientHost, id: u32, known: &mut Known) {
    known.shown = None;
    known.record = None;
    if let Some(texture) = known.texture.take() {
        let done = host.free_dynamic_texture(&texture);
        let left = host.dynamic_texture_budget();
        log::debug!("the height map {id} is not shown any more: {done:?}, {left:?}");
    }
}

pub fn left_the_world(host: &mut dyn ClientHost) {
    let mut cache = cache();
    for (id, mut known) in cache.known.drain() {
        free(host, id, &mut known);
    }
}
