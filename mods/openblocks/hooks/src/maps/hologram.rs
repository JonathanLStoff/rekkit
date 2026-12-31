//! The maps the projectors in view and the open screen show, as this client's textures
//! (`HeightMapRenderer`). The original keeps every map it ever drew; here one that nobody has seen
//! for a while is freed, and a changed one takes the place of the old.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::maps::hologram::{Hologram, planes};
use ox::maps::projector::is_active;
use ox::maps::record::Record;

use super::data;

/// Ticks after which a map nobody saw is freed.
const FORGOTTEN: u64 = 200;
/// Maps shown at the same time.
const MOST: usize = 256;

/// A map on the graphics card.
pub struct Shown {
    pub planes: Hologram,
    /// Its texture, for a screen and for the world.
    pub name: String,
    pub look: RenderTypeRef,
}

struct Known {
    /// The last tick somebody saw it.
    seen: u64,
    /// The record it was made of. A changed map has another one.
    record: Option<Arc<Record>>,
    texture: Option<Identifier>,
    shown: Option<Arc<Shown>>,
}

#[derive(Default)]
struct Cache {
    ticks: u64,
    /// How many textures were made, and so the newest one's number.
    made: u64,
    known: HashMap<u32, Known>,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

fn cache() -> MutexGuard<'static, Cache> {
    CACHE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// The map with this number, for one who looks at it now. None while it is not here yet.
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

/// Makes what was looked at and is new or changed, and frees what nobody looks at any more.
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
        // While it is asked for again the old one stays.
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
