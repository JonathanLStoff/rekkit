use super::dimension::DIMENSION;
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use tc::maze::{self, Maze};
use tc::maze_rooms;

const OVERWORLD: &str = "minecraft:overworld";
const CONTROLLER_NAME: &str = "thaumrust_4:eldritch";
const BASE_Y: i32 = 50;
const CELLS_PER_TICK: usize = 2;
const REQUESTS_PER_TICK: usize = 8;
const STRIDE: i64 = 64;
const SLOT_COLUMNS: i64 = 1024;
const ARRIVAL_COOLDOWN: i32 = 100;
const SEARCH: i32 = 3;
const PORTAL: &str = "thaumrust_4:eldritch_portal";
const AIR: &str = "minecraft:air";
const FILE_PREFIX: &str = "eldritch_maze_";
const INDEX_FILE: &str = "eldritch_altars.json";
const SLOTS_FILE: &str = "eldritch_slots.json";

#[derive(Clone)]
struct Record {
    altar: [i32; 3],
    dim: String,
    seed: u64,
    slot: u64,
    maze: Maze,
    built: Vec<(usize, usize)>,
}

struct Saved {
    dim: String,
    slot: Option<u64>,
    built: Vec<(usize, usize)>,
}

type CellKey = ([i32; 3], (usize, usize));

static CONTROLLER: OnceLock<TicketController> = OnceLock::new();
static PENDING: Mutex<Vec<[i32; 3]>> = Mutex::new(Vec::new());
static LOADED: Mutex<bool> = Mutex::new(false);
static MAZES: Mutex<BTreeMap<[i32; 3], Record>> = Mutex::new(BTreeMap::new());
static TICKETS: Mutex<BTreeMap<CellKey, ChunkRequestTicket>> = Mutex::new(BTreeMap::new());
static COOLING: Mutex<BTreeMap<u32, i32>> = Mutex::new(BTreeMap::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn register(r: &mut dyn Registrar) {
    let _ = CONTROLLER.set(r.register_ticket_controller(CONTROLLER_NAME, false));
}

pub fn request(altar: [i32; 3]) {
    lock(&PENDING).push(altar);
}

fn origin(slot: u64) -> (i32, i32) {
    let s = slot as i64;
    (
        ((s % SLOT_COLUMNS) * STRIDE) as i32,
        ((s / SLOT_COLUMNS) * STRIDE) as i32,
    )
}

fn file(altar: [i32; 3]) -> Option<ConfigPath> {
    ConfigPath::new(&format!(
        "{FILE_PREFIX}{:x}_{:x}_{:x}.json",
        altar[0] as u32, altar[1] as u32, altar[2] as u32
    ))
    .ok()
}

fn read_json(host: &mut dyn ServerHost, name: &str) -> Option<::serde_json::Value> {
    let path = ConfigPath::new(name).ok()?;
    let bytes = host.world_data_files().read(&path).ok()?;
    ::serde_json::from_slice(&bytes).ok()
}

fn write_json(host: &mut dyn ServerHost, name: &str, value: &::serde_json::Value) -> bool {
    let Ok(path) = ConfigPath::new(name) else {
        return false;
    };
    let Ok(bytes) = ::serde_json::to_vec(value) else {
        return false;
    };
    match host.world_data_files().write(&path, &bytes) {
        Ok(()) => true,
        Err(error) => {
            log::error!("thaumrust_4: {name} not saved: {error:?}");
            false
        }
    }
}

fn save(host: &mut dyn ServerHost, rec: &Record) {
    let Some(path) = file(rec.altar) else {
        return;
    };
    let built: Vec<[usize; 2]> = rec.built.iter().map(|&(x, y)| [x, y]).collect();
    let value = ::serde_json::json!({
        "altar": rec.altar,
        "dim": rec.dim,
        "seed": rec.seed,
        "slot": rec.slot,
        "built": built,
    });
    let Ok(bytes) = ::serde_json::to_vec(&value) else {
        return;
    };
    if let Err(error) = host.world_data_files().write(&path, &bytes) {
        log::error!("thaumrust_4: maze of {:?} not saved: {error:?}", rec.altar);
    }
}

fn read_saved(host: &mut dyn ServerHost, altar: [i32; 3]) -> Option<Saved> {
    let path = file(altar)?;
    let bytes = host.world_data_files().read(&path).ok()?;
    let value = ::serde_json::from_slice::<::serde_json::Value>(&bytes).ok()?;
    let built = value
        .get("built")
        .and_then(|b| b.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|c| Some((c.get(0)?.as_u64()? as usize, c.get(1)?.as_u64()? as usize)))
                .collect()
        })
        .unwrap_or_default();
    Some(Saved {
        dim: value
            .get("dim")
            .and_then(|d| d.as_str())
            .unwrap_or_default()
            .to_owned(),
        slot: value.get("slot").and_then(|s| s.as_u64()),
        built,
    })
}

fn next_slot(host: &mut dyn ServerHost) -> Option<u64> {
    let used = read_json(host, SLOTS_FILE)
        .and_then(|v| v.get("next").and_then(|n| n.as_u64()))
        .unwrap_or(0);
    write_json(host, SLOTS_FILE, &::serde_json::json!({ "next": used + 1 })).then_some(used)
}

fn index(host: &mut dyn ServerHost) -> Vec<[i32; 3]> {
    read_json(host, INDEX_FILE)
        .and_then(|v| ::serde_json::from_value(v).ok())
        .unwrap_or_default()
}

fn add_index(host: &mut dyn ServerHost, altar: [i32; 3]) {
    let mut list = index(host);
    if list.contains(&altar) {
        return;
    }
    list.push(altar);
    if let Ok(value) = ::serde_json::to_value(&list) {
        write_json(host, INDEX_FILE, &value);
    }
}

fn open(host: &mut dyn ServerHost, altar: [i32; 3]) -> bool {
    if lock(&MAZES).contains_key(&altar) {
        return true;
    }
    let Some(world) = host.level(OVERWORLD).and_then(|l| l.seed(&*host)) else {
        return false;
    };
    let saved = read_saved(host, altar);
    let slot = match saved.as_ref().and_then(|s| s.slot) {
        Some(slot) => slot,
        None => match next_slot(host) {
            Some(slot) => slot,
            None => return false,
        },
    };
    let seed = maze::seed_for(world, (altar[0], altar[2]));
    let (w, h) = maze::dims(seed);
    let Some(maze) = maze::build(seed, w, h) else {
        return false;
    };
    let dim = saved.as_ref().map(|s| s.dim.clone()).unwrap_or_default();
    let built = saved.map(|s| s.built).unwrap_or_default();
    let rec = Record {
        altar,
        dim,
        seed,
        slot,
        maze,
        built,
    };
    save(host, &rec);
    add_index(host, altar);
    lock(&MAZES).insert(altar, rec);
    true
}

fn build_cell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    rec: &Record,
    (x, y): (usize, usize),
) -> bool {
    let (ox, oz) = origin(rec.slot);
    let chunk = [ox + x as i32, oz + y as i32];
    let cell_seed = rec.seed.wrapping_add((y * rec.maze.w + x) as u64);
    let blocks = maze_rooms::cell_blocks(
        [chunk[0] * 16, BASE_Y, chunk[1] * 16],
        rec.maze.feature(x, y),
        rec.maze.walls(x, y),
        cell_seed,
    );
    for &(pos, name) in &blocks {
        let Some(state) = host.block_state_id(name) else {
            return false;
        };
        let placed = level.set_block(
            host,
            pos,
            state,
            BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS,
        );
        if !matches!(placed, Ok(true)) {
            return false;
        }
    }
    blocks
        .iter()
        .all(|&(pos, name)| name_at(&*host, level, pos).as_deref() == Some(name))
}

pub fn tick(host: &mut dyn ServerHost) {
    let mut pending: Vec<[i32; 3]> = std::mem::take(&mut *lock(&PENDING));
    {
        let mut loaded = lock(&LOADED);
        if !*loaded {
            *loaded = true;
            pending.extend(index(host));
        }
    }
    let retry: Vec<[i32; 3]> = pending.into_iter().filter(|&a| !open(host, a)).collect();
    lock(&PENDING).extend(retry);
    let Some(level) = host.level(DIMENSION) else {
        return;
    };
    let Some(&controller) = CONTROLLER.get() else {
        return;
    };
    let altars: Vec<[i32; 3]> = lock(&MAZES).keys().copied().collect();
    let mut requests = 0;
    for altar in altars {
        let Some(mut rec) = lock(&MAZES).get(&altar).cloned() else {
            continue;
        };
        let (ex, ey) = maze::entrance(rec.maze.w, rec.maze.h);
        let mut order: Vec<(usize, usize)> = (0..rec.maze.h)
            .flat_map(|y| (0..rec.maze.w).map(move |x| (x, y)))
            .collect();
        order.sort_by_key(|&(x, y)| x.abs_diff(ex) + y.abs_diff(ey));
        let mut built_now = 0;
        for cell in order {
            if built_now >= CELLS_PER_TICK {
                break;
            }
            if rec.built.contains(&cell) {
                continue;
            }
            let key = (altar, cell);
            let known = lock(&TICKETS).get(&key).copied();
            let ticket = match known {
                Some(ticket) => ticket,
                None => {
                    if requests >= REQUESTS_PER_TICK {
                        continue;
                    }
                    let (ox, oz) = origin(rec.slot);
                    let chunk = [ox + cell.0 as i32, oz + cell.1 as i32];
                    let Some(ticket) = level.request_chunk(host, chunk, controller, true) else {
                        continue;
                    };
                    requests += 1;
                    lock(&TICKETS).insert(key, ticket);
                    ticket
                }
            };
            match ticket.state(&*host) {
                Some(ChunkTicketState::Ready) => {}
                Some(ChunkTicketState::Pending) => continue,
                _ => {
                    lock(&TICKETS).remove(&key);
                    continue;
                }
            }
            if build_cell(host, level, &rec, cell) {
                rec.built.push(cell);
                built_now += 1;
                ticket.release(host);
                lock(&TICKETS).remove(&key);
            }
        }
        if built_now > 0 {
            save(host, &rec);
            lock(&MAZES).insert(altar, rec);
        }
    }
}

fn name_at(host: &dyn ServerHost, level: LevelRef, at: [i32; 3]) -> Option<String> {
    let state = level.block_state(host, at)?;
    Some(state.block().id(host).to_string())
}

fn arrival_spot(host: &dyn ServerHost, level: LevelRef, altar: [i32; 3]) -> Option<[f64; 3]> {
    let mut around: Vec<[i32; 2]> = (-SEARCH..=SEARCH)
        .flat_map(|dx| (-SEARCH..=SEARCH).map(move |dz| [altar[0] + dx, altar[2] + dz]))
        .collect();
    around.sort_by_key(|[x, z]| (x - altar[0]).abs().max((z - altar[2]).abs()));
    around.iter().find_map(|&[x, z]| {
        (altar[1] - SEARCH..=altar[1] + SEARCH)
            .rev()
            .find(|&y| {
                name_at(host, level, [x, y, z]).as_deref() == Some(AIR)
                    && name_at(host, level, [x, y + 1, z]).as_deref() == Some(AIR)
                    && name_at(host, level, [x, y - 1, z]).is_some_and(|n| n != AIR)
            })
            .map(|y| [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5])
    })
}

pub fn portal_step(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if event.kind != "minecraft:player" {
        return;
    }
    let Some(entity) = host.entity(event.entity) else {
        return;
    };
    let Some(level) = entity.level(&*host) else {
        return;
    };
    let Some(at) = entity.position(&*host) else {
        return;
    };
    let Some(now) = entity.tick_count(&*host) else {
        return;
    };
    let pos = [
        at[0].floor() as i32,
        at[1].floor() as i32,
        at[2].floor() as i32,
    ];
    if name_at(&*host, level, pos).as_deref() != Some(PORTAL) {
        return;
    }
    let target = if event.dimension == DIMENSION {
        let found = lock(&MAZES).values().find_map(|rec| {
            let (ox, oz) = origin(rec.slot);
            let (ex, ey) = maze::entrance(rec.maze.w, rec.maze.h);
            let ex_chunk = [ox + ex as i32, oz + ey as i32];
            let inside =
                pos[0].div_euclid(16) == ex_chunk[0] && pos[2].div_euclid(16) == ex_chunk[1];
            inside.then(|| (rec.dim.clone(), rec.altar))
        });
        found.and_then(|(dim, altar)| {
            let back = host.level(&dim)?;
            let spot = arrival_spot(&*host, back, altar)?;
            Some((dim, spot))
        })
    } else {
        let altar = [pos[0], pos[1] - 1, pos[2]];
        let found = {
            let mut mazes = lock(&MAZES);
            mazes.get_mut(&altar).map(|rec| {
                let changed = rec.dim != event.dimension;
                event.dimension.clone_into(&mut rec.dim);
                (changed, rec.clone())
            })
        };
        let Some((changed, rec)) = found else {
            return;
        };
        if changed {
            save(host, &rec);
        }
        if !rec.built.contains(&maze::entrance(rec.maze.w, rec.maze.h)) {
            return;
        }
        let (ox, oz) = origin(rec.slot);
        let (ex, ey) = maze::entrance(rec.maze.w, rec.maze.h);
        let spot = [
            f64::from((ox + ex as i32) * 16 + 8) + 0.5,
            f64::from(BASE_Y + 1),
            f64::from((oz + ey as i32) * 16 + 8) + 0.5,
        ];
        Some((DIMENSION.to_owned(), spot))
    };
    let Some((dest, spot)) = target else {
        return;
    };
    if host.level(&dest).is_none() {
        return;
    }
    {
        let mut cooling = lock(&COOLING);
        if cooling.get(&event.entity).is_some_and(|&until| now < until) {
            return;
        }
        cooling.insert(event.entity, now + ARRIVAL_COOLDOWN);
    }
    entity.teleport_to_level(host, &dest, spot, None);
}
