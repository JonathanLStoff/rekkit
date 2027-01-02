use crate::worldgen::terrain;
use ::serde_json::{self, Value};
use ex::age::AgeSpec;
use ex::age::spec::Feature;
use ex::instability::score::{missing_penalty, score};
use ex::instability::selection;
use mod_api::*;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

pub const AGES: usize = 64;
const NAMESPACE: &str = "mystcraft";
const GENERATOR: &str = "mystcraft:age";
const NOISE_SETTINGS: &str = "mystcraft:age";
const FOLDER: &str = "mystcraft";
const FILE: &str = "ages.json";

#[derive(Clone)]
struct Slot {
    spec: Arc<AgeSpec>,
    spawn: Option<[f64; 3]>,
}

static TABLE: RwLock<Vec<Option<Slot>>> = RwLock::new(Vec::new());
static BROKEN: AtomicBool = AtomicBool::new(false);

pub fn dimension(slot: usize) -> String {
    format!("{NAMESPACE}:age_{slot}")
}

pub fn register(r: &mut dyn Registrar) {
    for slot in 0..AGES {
        r.register_dimension(
            &format!("age_{slot}"),
            DimensionSettings {
                min_y: 0,
                height: 128,
                logical_height: 128,
                has_skylight: true,
                generator: GENERATOR.into(),
                noise_settings: NOISE_SETTINGS.into(),
                skybox: "none".into(),
                hide_sun: true,
                hide_moon: true,
                hide_sunrise: true,
                ..DimensionSettings::default()
            },
        );
    }
}

pub fn spec(slot: usize) -> Option<Arc<AgeSpec>> {
    TABLE
        .read()
        .ok()?
        .get(slot)?
        .as_ref()
        .map(|slot| slot.spec.clone())
}

pub fn wants_structures(slot: usize) -> bool {
    spec(slot).is_some_and(|spec| {
        spec.features.iter().any(|f| {
            matches!(
                f,
                Feature::Mineshafts
                    | Feature::Strongholds
                    | Feature::Villages
                    | Feature::NetherFortress
            )
        })
    })
}

pub fn slot_of(dimension_id: &str) -> Option<usize> {
    let slot = dimension_id
        .strip_prefix(NAMESPACE)?
        .strip_prefix(":age_")?
        .parse::<usize>()
        .ok()?;
    (dimension(slot) == dimension_id && spec(slot).is_some()).then_some(slot)
}

pub fn spawn(slot: usize) -> Option<[f64; 3]> {
    TABLE.read().ok()?.get(slot)?.as_ref()?.spawn
}

pub fn set_spawn(host: &dyn ServerHost, slot: usize, pos: [f64; 3]) -> bool {
    let Some(path) = path(host) else {
        return false;
    };
    let Ok(mut table) = TABLE.write() else {
        return false;
    };
    let Some(Some(bound)) = table.get_mut(slot) else {
        return false;
    };
    bound.spawn = Some(pos);
    match write(&path, &table) {
        Ok(()) => true,
        Err(error) => {
            log::error!("mystcraft: the spawn of age {slot} was not saved: {error}");
            false
        }
    }
}

pub fn has_free_slot() -> bool {
    TABLE
        .read()
        .is_ok_and(|table| (0..AGES).any(|slot| table.get(slot).is_none_or(Option::is_none)))
}

pub fn bind(host: &dyn ServerHost, spec: AgeSpec) -> Option<usize> {
    let slot = TABLE
        .read()
        .ok()
        .and_then(|table| (0..AGES).find(|&slot| table.get(slot).is_none_or(Option::is_none)))?;
    bind_at(host, spec, slot)
}

pub fn bind_at(host: &dyn ServerHost, mut spec: AgeSpec, slot: usize) -> Option<usize> {
    if BROKEN.load(Ordering::Relaxed) {
        return None;
    }
    let path = path(host)?;
    spec.instability += missing_penalty(
        !spec.sky.sun.is_empty(),
        !spec.sky.moon.is_empty(),
        !spec.biomes.is_empty(),
    );
    let difficulty = crate::config().difficulty.parse::<u8>().ok();
    let score = score(spec.instability, difficulty);
    spec.effects = selection::effects(&selection::choose(spec.seed, score));
    let mut table = TABLE.write().ok()?;
    if slot >= AGES || table.get(slot).is_some_and(Option::is_some) {
        return None;
    }
    terrain::remember(host, &spec);
    if table.len() <= slot {
        table.resize(slot + 1, None);
    }
    table[slot] = Some(Slot {
        spec: Arc::new(spec),
        spawn: None,
    });
    match write(&path, &table) {
        Ok(()) => Some(slot),
        Err(error) => {
            table[slot] = None;
            log::error!("mystcraft: age {slot} was not bound, its table was not saved: {error}");
            None
        }
    }
}

pub fn release(host: &dyn ServerHost, slot: usize) {
    let Some(path) = path(host) else {
        return;
    };
    let Ok(mut table) = TABLE.write() else {
        return;
    };
    let Some(old) = table.get_mut(slot).and_then(Option::take) else {
        return;
    };
    if let Err(error) = write(&path, &table) {
        table[slot] = Some(old);
        log::error!(
            "mystcraft: age {slot} could not be released, its table was not saved: {error}"
        );
    }
}

pub fn load(host: &dyn ServerHost) {
    let Some(path) = path(host) else {
        return;
    };
    let part = path.with_extension("part");
    if let Some(Err(error)) =
        (!path.exists() && part.exists()).then(|| std::fs::rename(&part, &path))
    {
        BROKEN.store(true, Ordering::Relaxed);
        log::warn!(
            "mystcraft: the age table could not be recovered ({error}); no age is bound this session"
        );
        return;
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            BROKEN.store(true, Ordering::Relaxed);
            log::warn!(
                "mystcraft: the age table could not be read ({error}); no age is bound this session"
            );
            return;
        }
    };
    let parsed = serde_json::from_str::<Value>(&text)
        .ok()
        .and_then(|json| read_table(&json));
    let Some(table) = parsed else {
        set_aside(&path);
        return;
    };
    for entry in table.iter().flatten() {
        terrain::remember(host, &entry.spec);
    }
    if let Ok(mut current) = TABLE.write() {
        *current = table;
    }
}

pub fn stopped() {
    if let Ok(mut table) = TABLE.write() {
        table.clear();
    }
    BROKEN.store(false, Ordering::Relaxed);
}

fn path(host: &dyn ServerHost) -> Option<PathBuf> {
    data_file(host, FILE)
}

pub fn data_file(host: &dyn ServerHost, name: &str) -> Option<PathBuf> {
    Some(host.world_dir()?.join(FOLDER).join(name))
}

fn read_table(json: &Value) -> Option<Vec<Option<Slot>>> {
    let mut table: Vec<Option<Slot>> = Vec::new();
    for record in json.get("ages")?.as_array()? {
        let slot = usize::try_from(record.get("slot")?.as_u64()?).ok()?;
        if slot >= AGES || table.get(slot).is_some_and(Option::is_some) {
            return None;
        }
        let mut spec = serde_json::from_value::<AgeSpec>(record.get("spec")?.clone()).ok()?;
        if spec.effects.is_empty() {
            let difficulty = crate::config().difficulty.parse::<u8>().ok();
            let score = score(spec.instability, difficulty);
            spec.effects = selection::effects(&selection::choose(spec.seed, score));
        }
        let spawn = match record.get("spawn")? {
            Value::Null => None,
            point => Some(read_point(point)?),
        };
        if table.len() <= slot {
            table.resize(slot + 1, None);
        }
        table[slot] = Some(Slot {
            spec: Arc::new(spec),
            spawn,
        });
    }
    Some(table)
}

fn read_point(value: &Value) -> Option<[f64; 3]> {
    let parts = value.as_array()?;
    Some([
        parts.first()?.as_f64()?,
        parts.get(1)?.as_f64()?,
        parts.get(2)?.as_f64()?,
    ])
}

fn write(path: &Path, table: &[Option<Slot>]) -> Result<(), String> {
    let ages: Vec<Value> = table
        .iter()
        .enumerate()
        .filter_map(|(slot, entry)| entry.as_ref().map(|bound| (slot, bound)))
        .map(|(slot, bound)| {
            let spawn = bound
                .spawn
                .map_or(Value::Null, |[x, y, z]| serde_json::json!([x, y, z]));
            Ok(serde_json::json!({
                "slot": slot,
                "spec": serde_json::to_value(&*bound.spec).map_err(|error| error.to_string())?,
                "spawn": spawn,
            }))
        })
        .collect::<Result<_, String>>()?;
    let json = serde_json::to_vec(&serde_json::json!({ "ages": ages }))
        .map_err(|error| error.to_string())?;
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    }
    let part = path.with_extension("part");
    let mut file = std::fs::File::create(&part).map_err(|error| error.to_string())?;
    file.write_all(&json).map_err(|error| error.to_string())?;
    file.sync_all().map_err(|error| error.to_string())?;
    drop(file);
    std::fs::rename(&part, path).map_err(|error| error.to_string())
}

fn set_aside(path: &Path) {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let moved = path.with_file_name(format!("ages.damaged-{stamp}.json"));
    match std::fs::rename(path, &moved) {
        Ok(()) => log::warn!(
            "mystcraft: the age table was damaged and was kept as {}; the ages start empty",
            moved.display()
        ),
        Err(error) => {
            BROKEN.store(true, Ordering::Relaxed);
            log::warn!(
                "mystcraft: the age table was damaged and could not be moved aside ({error}); no age is bound this session"
            );
        }
    }
}
