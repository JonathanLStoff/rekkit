use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::imaginary::rule::{Drawing, Helmet, View, sense};
use rekkit_hooks::game::Game;

use super::block_entity::{IMAGINARY, drawing};
use super::glasses;

const AGAIN: u8 = 3;
const REFRESH: u32 = 40;
const AROUND: i32 = 8;
const REREAD: u32 = 5;
const READ: i32 = 16;

#[derive(Clone, Copy)]
struct Cell {
    drawing: Drawing,
    stamp: u64,
}

type Cells = HashMap<[i32; 3], Cell>;

struct Watcher {
    dimension: String,
    helmet: Helmet,
    seen: u64,
    ticks: u32,
    shown: HashMap<[i32; 3], (u64, View)>,
    again: HashMap<[i32; 3], u8>,
}

#[derive(Default)]
struct Server {
    levels: HashMap<String, HashMap<[i32; 2], Cells>>,
    players: HashMap<u128, Watcher>,
    stamp: u64,
}

static SERVER: LazyLock<Mutex<Server>> = LazyLock::new(Mutex::default);

fn server() -> MutexGuard<'static, Server> {
    SERVER.lock().unwrap_or_else(PoisonError::into_inner)
}

fn chunk([x, _, z]: [i32; 3]) -> [i32; 2] {
    [x >> 4, z >> 4]
}

fn near(a: [i32; 3], b: [i32; 3], reach: i32) -> bool {
    a.into_iter()
        .zip(b)
        .all(|(a, b)| a.abs_diff(b) <= reach as u32)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn drawn(game: &Game, pos: [i32; 3], drawing: Drawing) {
    let mut server = server();
    server.stamp += 1;
    let stamp = server.stamp;
    let dimension = game.level.dimension_id().to_string();
    let chunks = server.levels.entry(dimension).or_default();
    let cells = chunks.entry(chunk(pos)).or_default();
    cells.insert(pos, Cell { drawing, stamp });
}

pub fn server_stopped() {
    *server() = Server::default();
}

pub fn chunk_sent(event: &ChunkSentEvent) {
    let player = event.player.uuid();
    if let Some(watcher) = server().players.get_mut(&player) {
        let sent = event.chunk.pos();
        watcher.shown.retain(|&pos, _| chunk(pos) != sent);
        watcher.seen = 0;
    }
}

pub fn not_solid(
    host: &dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    at: [f64; 3],
    reach: i32,
) -> Option<Vec<[i32; 3]>> {
    let mut server = server();
    let chunks = server.levels.get_mut(level.dimension_id())?;
    let at = at.map(|at| at.floor() as i32);
    let [x, _, z] = at;
    let (low, high) = (
        chunk([x - reach, 0, z - reach]),
        chunk([x + reach, 0, z + reach]),
    );
    let mut helmet = None;
    let mut open = Vec::new();
    for x in low[0]..=high[0] {
        for z in low[1]..=high[1] {
            let Some(cells) = chunks.get_mut(&[x, z]) else {
                continue;
            };
            cells.retain(|&pos, cell| {
                if !near(pos, at, reach) {
                    return true;
                }
                if !stands(host, level, pos) {
                    return false;
                }
                let helmet = *helmet.get_or_insert_with(|| glasses::worn(host, player));
                if !sense(Some(helmet), cell.drawing).solid {
                    open.push(pos);
                }
                true
            });
        }
    }
    Some(open)
}

fn stands(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block(host, pos)
        .is_some_and(|block| block.id(host) == IMAGINARY)
}

pub fn player_tick_pre(host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
    if server().levels.is_empty() {
        return None;
    }
    let uuid = player.uuid();
    let level = player.level(&*host)?;
    let dimension = level.dimension_id().to_string();
    let helmet = glasses::worn(&*host, player);
    let at = player
        .entity()
        .position(&*host)?
        .map(|at| at.floor() as i32);

    let mut server = server();
    let Server {
        levels,
        players,
        stamp,
    } = &mut *server;
    let watcher = players.entry(uuid).or_insert_with(|| Watcher {
        dimension: dimension.clone(),
        helmet,
        seen: 0,
        ticks: 0,
        shown: HashMap::new(),
        again: HashMap::new(),
    });
    if watcher.dimension != dimension {
        watcher.shown.clear();
        watcher.again.clear();
        watcher.seen = 0;
        watcher.dimension.clone_from(&dimension);
    }
    watcher.ticks = watcher.ticks.wrapping_add(1);
    if watcher.ticks.is_multiple_of(REREAD) {
        reread(&*host, level, levels.get_mut(&dimension)?, at, stamp);
    }
    if watcher.seen != *stamp || watcher.helmet != helmet {
        watcher.seen = *stamp;
        watcher.helmet = helmet;
        look(&*host, level, levels.get_mut(&dimension)?, watcher);
    }
    if watcher.ticks.is_multiple_of(REFRESH) {
        let Watcher { shown, again, .. } = watcher;
        for &pos in shown.keys().filter(|&&pos| near(pos, at, AROUND)) {
            again.entry(pos).or_insert(1);
        }
    }
    let states = host.block_states();
    let sent: Vec<_> = watcher
        .again
        .keys()
        .filter_map(|&pos| {
            let state = level.block_state(&*host, pos)?;
            if state.block().id(&*host) != IMAGINARY {
                return None;
            }
            let view = watcher
                .shown
                .get(&pos)
                .map_or(View::Normal, |&(_, view)| view);
            Some((pos, state.with(&states, "view", view.name()).ok()?))
        })
        .collect();
    watcher.again.retain(|_, times| {
        *times -= 1;
        *times > 0
    });
    drop(server);
    for (pos, state) in sent {
        if let Err(error) = player.show_block(host, pos, state) {
            log::debug!("a player's own view of {pos:?} was not sent: {error:?}");
        }
    }
    None
}

fn reread(
    host: &dyn ServerHost,
    level: LevelRef,
    chunks: &mut HashMap<[i32; 2], Cells>,
    at: [i32; 3],
    stamp: &mut u64,
) {
    let [x, _, z] = at;
    let low = chunk([x - READ, 0, z - READ]);
    let high = chunk([x + READ, 0, z + READ]);
    for x in low[0]..=high[0] {
        for z in low[1]..=high[1] {
            for (&pos, cell) in chunks.get_mut(&[x, z]).into_iter().flatten() {
                let data = host
                    .block_entity(level, pos)
                    .filter(|_| near(pos, at, READ))
                    .and_then(|entity| entity.data(host));
                let now = data.map_or(cell.drawing, |data| drawing(&data));
                if now != cell.drawing {
                    *stamp += 1;
                    *cell = Cell {
                        drawing: now,
                        stamp: *stamp,
                    };
                }
            }
        }
    }
}

fn look(
    host: &dyn ServerHost,
    level: LevelRef,
    chunks: &mut HashMap<[i32; 2], Cells>,
    watcher: &mut Watcher,
) {
    for cells in chunks.values_mut() {
        cells.retain(|&pos, cell| {
            if !stands(host, level, pos) {
                watcher.shown.remove(&pos);
                return false;
            }
            let view = sense(Some(watcher.helmet), cell.drawing).view();
            let has = watcher.shown.get(&pos).copied();
            if view == View::Normal {
                if watcher.shown.remove(&pos).is_some() {
                    watcher.again.insert(pos, AGAIN);
                }
            } else if has != Some((cell.stamp, view)) {
                watcher.shown.insert(pos, (cell.stamp, view));
                watcher.again.insert(pos, AGAIN);
            }
            true
        });
    }
    chunks.retain(|_, cells| !cells.is_empty());
}

fn may_click(host: &dyn ServerHost, player: u128, level: LevelRef, pos: [i32; 3]) -> bool {
    if let Some(Watcher { shown, again, .. }) = server().players.get_mut(&player) {
        for &pos in shown.keys().filter(|&&shown| near(shown, pos, 2)) {
            again.insert(pos, AGAIN);
        }
    }
    if !stands(host, level, pos) {
        return true;
    }
    let helmet = host
        .player(player)
        .map_or(Helmet::Other, |player| glasses::worn(host, player));
    let data = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(host));
    sense(Some(helmet), drawing(&data.unwrap_or_default())).selectable
}

pub fn right_click_block(host: &HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };
    let Some(level) = host.level(host.dimension()) else {
        return Flow::Continue;
    };
    if may_click(&**host, event.click.player, level, event.click.pos) {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Fail;
    Flow::Cancel
}

pub fn left_click_block(host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
    let clicks = || {
        let player = host.acting_player()?.uuid();
        let level = host.level(host.dimension())?;
        Some(may_click(&*host, player, level, event.pos))
    };
    if clicks() == Some(false) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
