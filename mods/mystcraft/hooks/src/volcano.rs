use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};

use ::serde_json::{self, Value};
use mod_api::*;

use crate::ages;

const TICK_CAP: usize = 27;
const PIPE_FLOOR: i32 = 0;
const CRATER_HEIGHT: i32 = 3;
const LAVA: &str = "mystcraft:lavaflow";
const CONTROLLER: &str = "mystcraft:volcanocontroller";
const ACTIVE_CAP: usize = 256;
const FILE: &str = "volcanoes.json";

type Progress = HashMap<(String, [i32; 3]), usize>;

static PROGRESS: OnceLock<Mutex<Progress>> = OnceLock::new();
static ACTIVE: Mutex<Vec<(String, [i32; 3])>> = Mutex::new(Vec::new());
static BUDGET: Mutex<(i64, usize)> = Mutex::new((i64::MIN, 0));
static LOADED: AtomicBool = AtomicBool::new(false);
static SAVED_AT: AtomicI64 = AtomicI64::new(i64::MIN);
static PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
const SAVE_EVERY: i64 = 200;

fn progress() -> &'static Mutex<Progress> {
    PROGRESS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn at(pos: BlockPos) -> [i32; 3] {
    [pos.x, pos.y, pos.z]
}

fn open(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    let chunk = [pos[0].div_euclid(16), pos[2].div_euclid(16)];
    if !level
        .chunk_ref(host, chunk)
        .is_some_and(|chunk| chunk.loaded(host))
    {
        return false;
    }
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let name = host.block_state_string(state).unwrap_or_default();
    matches!(
        name.strip_prefix("minecraft:").unwrap_or(&name),
        "air" | "cave_air" | "void_air" | "water" | "lava"
    )
}

fn plan(top: [i32; 3]) -> Vec<[i32; 3]> {
    let [x, y, z] = top;
    let mut cells = Vec::new();
    for dx in -1..=1 {
        for dz in -1..=1 {
            cells.push([x + dx, y + 1, z + dz]);
        }
    }
    for py in (PIPE_FLOOR..y).rev() {
        for dx in -1..=1 {
            for dz in -1..=1 {
                cells.push([x + dx, py, z + dz]);
            }
        }
    }
    for dy in 2..=CRATER_HEIGHT {
        cells.push([x, y + dy, z]);
    }
    cells
}

fn budget_left(now: i64) -> usize {
    let Ok(budget) = BUDGET.lock() else {
        return 0;
    };
    if budget.0 == now {
        TICK_CAP.saturating_sub(budget.1)
    } else {
        TICK_CAP
    }
}

fn spend(now: i64, used: usize) {
    if let Ok(mut budget) = BUDGET.lock() {
        if budget.0 != now {
            *budget = (now, 0);
        }
        budget.1 = budget.1.saturating_add(used);
    }
}

fn read_top(value: &Value) -> Option<[i32; 3]> {
    let parts = value.as_array()?;
    let at = |index: usize| {
        parts
            .get(index)?
            .as_i64()
            .and_then(|coord| i32::try_from(coord).ok())
    };
    Some([at(0)?, at(1)?, at(2)?])
}

fn ensure_loaded(host: &dyn ServerHost) {
    if LOADED.swap(true, Ordering::Relaxed) {
        return;
    }
    let Some(path) = ages::data_file(host, FILE) else {
        return;
    };
    if let Ok(mut known) = PATH.lock() {
        *known = Some(path.clone());
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<Value>(&text) else {
        log::warn!(
            "mystcraft: the volcano table could not be parsed; unfinished volcanoes are not resumed"
        );
        return;
    };
    let records = json
        .get("volcanoes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut map = progress().lock().unwrap_or_else(|e| e.into_inner());
    for record in &records {
        let dimension = record.get("dimension").and_then(Value::as_str);
        let top = record.get("top").and_then(read_top);
        let next = record
            .get("next")
            .and_then(Value::as_u64)
            .and_then(|next| usize::try_from(next).ok());
        if let (Some(dimension), Some(top), Some(next)) = (dimension, top, next) {
            map.insert((dimension.to_string(), top), next);
        }
    }
}

fn save(path: &Path, snapshot: &Progress) {
    let records: Vec<Value> = snapshot
        .iter()
        .map(|((dimension, top), next)| {
            serde_json::json!({ "dimension": dimension, "top": top, "next": next })
        })
        .collect();
    let Ok(json) = serde_json::to_vec(&serde_json::json!({ "volcanoes": records })) else {
        return;
    };
    if let Some(folder) = path.parent() {
        let _ = std::fs::create_dir_all(folder);
    }
    let part = path.with_extension("part");
    let written = std::fs::write(&part, &json).and_then(|()| std::fs::rename(&part, path));
    if let Err(error) = written {
        log::warn!("mystcraft: the volcano table could not be saved ({error})");
    }
}

fn grow(host: &mut dyn ServerHost, level: LevelRef, top: [i32; 3]) -> bool {
    let Some(state) = host.block_state_id(LAVA) else {
        return true;
    };
    ensure_loaded(&*host);
    let now = level.game_time(&*host).unwrap_or(0);
    let cells = plan(top);
    let key = (level.dimension_id().to_string(), top);
    let start = progress()
        .lock()
        .map(|map| map.get(&key).copied().unwrap_or(0))
        .unwrap_or(0);
    if start >= cells.len() {
        return true;
    }
    let mut quota = budget_left(now);
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let mut next = start;
    while next < cells.len() && quota > 0 {
        let pos = cells[next];
        if open(&*host, level, pos) {
            let _ = level.set_block(host, pos, state, flags);
        }
        next += 1;
        quota -= 1;
    }
    spend(now, next - start);
    let snapshot = {
        let mut map = progress().lock().unwrap_or_else(|e| e.into_inner());
        map.insert(key, next);
        map.clone()
    };
    if now.saturating_sub(SAVED_AT.load(Ordering::Relaxed)) >= SAVE_EVERY {
        SAVED_AT.store(now, Ordering::Relaxed);
        write_known(&snapshot);
    }
    next >= cells.len()
}

pub fn erupt(host: &mut dyn ServerHost, level: LevelRef, top: [i32; 3]) {
    grow(host, level, top);
}

fn track(dimension: &str, pos: [i32; 3]) {
    let Ok(mut active) = ACTIVE.lock() else {
        return;
    };
    if active.len() < ACTIVE_CAP && !active.iter().any(|(d, p)| d == dimension && *p == pos) {
        active.push((dimension.to_string(), pos));
    }
}

pub fn drain(host: &mut dyn ServerHost) {
    let Ok(mut active) = ACTIVE.lock() else {
        return;
    };
    active.retain(|(dimension, top)| {
        let Some(level) = host.level(dimension) else {
            return false;
        };
        let Some(state) = level.block_state(&*host, *top) else {
            return true;
        };
        let name = host.block_state_string(state).unwrap_or_default();
        if name.split('[').next() != Some(CONTROLLER) {
            if let Ok(mut map) = progress().lock() {
                map.remove(&(dimension.clone(), *top));
            }
            return false;
        }
        !grow(host, level, *top)
    });
}

fn write_known(snapshot: &Progress) {
    let path = PATH.lock().ok().and_then(|known| known.clone());
    if let Some(path) = path {
        save(&path, snapshot);
    }
}

pub fn stopped() {
    LOADED.store(false, Ordering::Relaxed);
    let snapshot = progress().lock().map(|map| map.clone()).unwrap_or_default();
    write_known(&snapshot);
    SAVED_AT.store(i64::MIN, Ordering::Relaxed);
    if let Ok(mut known) = PATH.lock() {
        *known = None;
    }
    if let Ok(mut map) = progress().lock() {
        map.clear();
    }
    if let Ok(mut active) = ACTIVE.lock() {
        active.clear();
    }
}

struct Controller;

#[mod_api::horizon_part]
impl BlockPart for Controller {
    fn random_tick(&self, _: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        track(event.dimension.key().id(), at(event.pos));
        Flow::Continue
    }
}

pub(crate) fn register(registrar: &mut dyn Registrar) {
    let block = registrar.block_key(CONTROLLER);
    registrar.block_part(block, Controller);
}
