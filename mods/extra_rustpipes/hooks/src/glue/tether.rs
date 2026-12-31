use mod_api::*;
use rekkit_hooks::Game;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

const NAME: &str = "teleport_tether";
const BLOCK: &str = "extra_rustpipes:teleport_tether";
const KEY: &str = "lasers";
const BLUE: u32 = 0xFF_33_66_FF;
const RED: u32 = 0xFF_FF_33_33;

#[derive(PayloadCodec)]
struct Tethers {
    chunks: Vec<i32>,
}

static TICKETS: OnceLock<TicketController> = OnceLock::new();
type Place = (DimensionKey, [i32; 3]);

static HELD: LazyLock<Mutex<HashSet<Place>>> = LazyLock::new(Mutex::default);
static TO_CLIENT: OnceLock<ToClient<Tethers>> = OnceLock::new();

static SENT: LazyLock<Mutex<HashMap<u128, Vec<i32>>>> = LazyLock::new(Mutex::default);
const SEND_EVERY: i64 = 20;

static SEEN: Mutex<Vec<i32>> = Mutex::new(Vec::new());
static SHOWN: AtomicBool = AtomicBool::new(false);
static HEIGHT: AtomicI32 = AtomicI32::new(0);

pub fn register(r: &mut dyn Registrar) {
    let footprint = TicketFootprint::Compact3x3;
    let _ = TICKETS.set(r.register_ticket_controller_with_footprint(NAME, false, footprint));
    let entity = r.block_entity_type(NAME).blocks(&[NAME]).build();
    if let Err(error) = r.block_entity_part(&entity, Tether) {
        log::error!("{BLOCK}: {error:?}");
    }
    let shown = r
        .payload_handlers()
        .registrar("1")
        .play_to_client_typed::<Tethers>(
            PayloadId("extra_rustpipes:tethers".into()),
            |tethers, _| {
                if let Ok(mut seen) = SEEN.lock() {
                    seen.clone_from(&tethers.chunks);
                }
                Ok(())
            },
        );
    let _ = TO_CLIENT.set(shown);
    r.register_key_mapping(
        KeyRegistration::new(KEY, "key.keyboard.f9")
            .label("Turn on/off chunk loader boundries")
            .category("key.categories.extra_rustpipes"),
    );
}

fn hold(game: &mut Game, pos: [i32; 3], held: bool) {
    if let Some(&tickets) = TICKETS.get() {
        let chunk = ChunkRef::new(game.level, [pos[0] >> 4, pos[2] >> 4]);
        chunk.set_mod_forced(game.host, tickets, TicketOwner::Block(pos), held, false);
    }
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let mut game = Game::at(host, level);
    let mut gone = Vec::new();
    if let Ok(mut held) = HELD.lock() {
        if game.game_time() % SEND_EVERY == 0
            && let Some(&tickets) = TICKETS.get()
        {
            let saved = level.mod_forced_chunks(&*game.host, tickets);
            for (owner, _, _) in saved.into_iter().flatten() {
                if let TicketOwner::Block(pos) = owner {
                    held.insert((level.dimension(), pos));
                }
            }
        }
        held.retain(|&(dimension, pos)| {
            let stands = dimension != level.dimension()
                || !game.is_loaded(pos)
                || game.native_block(pos) == BLOCK;
            if !stands {
                gone.push(pos);
            }
            stands
        });
    }
    for pos in gone {
        hold(&mut game, pos, false);
    }
    if game.game_time() % SEND_EVERY == 0 {
        send(game.host, level);
    }
}

fn send(host: &mut dyn ServerHost, level: LevelRef) {
    let (Some(to_client), Ok(held), Ok(mut sent)) = (TO_CLIENT.get(), HELD.lock(), SENT.lock())
    else {
        return;
    };
    let here = held
        .iter()
        .filter(|(dimension, _)| *dimension == level.dimension());
    let mut chunks: Vec<_> = here.map(|(_, pos)| [pos[0] >> 4, pos[2] >> 4]).collect();
    chunks.sort_unstable();
    chunks.dedup();
    let chunks = chunks.concat();
    for player in host.players().server_players() {
        let here = player
            .level(&*host)
            .is_some_and(|at| at.dimension() == level.dimension());
        if !here || sent.get(&player.uuid()) == Some(&chunks) {
            continue;
        }
        let tethers = Tethers {
            chunks: chunks.clone(),
        };
        if to_client.send(host, player, &tethers).is_ok() {
            sent.insert(player.uuid(), tethers.chunks);
        }
    }
}

pub fn joined(player: u128) {
    if let Ok(mut sent) = SENT.lock() {
        sent.remove(&player);
    }
}

pub fn stopped() {
    if let (Ok(mut held), Ok(mut sent)) = (HELD.lock(), SENT.lock()) {
        held.clear();
        sent.clear();
    }
}

pub fn key(host: &mut dyn ClientHost) {
    if host.consume_click("extra_rustpipes", KEY) {
        SHOWN.fetch_xor(true, Ordering::Relaxed);
        let at = host
            .local_player()
            .and_then(|player| player.entity().position(&*host));
        if let Some(at) = at {
            HEIGHT.store(at[1].floor() as i32, Ordering::Relaxed);
        }
    }
}

pub fn outlines(_: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !SHOWN.load(Ordering::Relaxed) || !matches!(event.stage, RenderLevelStage::AfterLevel) {
        return;
    }
    let Ok(seen) = SEEN.lock() else {
        return;
    };
    let y = f64::from(HEIGHT.load(Ordering::Relaxed));
    let mut lines = Vec::new();
    for chunk in seen.as_chunks::<2>().0 {
        for (x, z) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
            let corner = [chunk[0] + x, chunk[1] + z].map(|c| f64::from(c * 16));
            square(&mut lines, corner, [0.0, 16.0], y, BLUE);
            square(&mut lines, corner, [7.0, 9.0], y, RED);
        }
    }
    if !lines.is_empty() {
        let _ = event.draw.lines(&lines);
    }
}

fn square(lines: &mut Vec<WorldLine>, corner: [f64; 2], [low, high]: [f64; 2], y: f64, color: u32) {
    let place = |x: f64, z: f64| [corner[0] + x, y, corner[1] + z];
    let round = [
        [low, low],
        [high, low],
        [high, high],
        [low, high],
        [low, low],
    ];
    lines.extend(round.windows(2).map(|ends| {
        let [from, to] = [ends[0], ends[1]].map(|[x, z]| place(x, z));
        WorldLine::new(from, to, color, 2.0, WorldDepth::Tested)
    }));
}

struct Tether;

#[mod_api::horizon_part]
impl BlockPart for Tether {}

#[mod_api::horizon_part]
impl BlockEntityPart for Tether {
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
        let place = (game.level.dimension(), event.pos);
        if HELD.lock().is_ok_and(|mut held| held.insert(place)) {
            hold(&mut game, event.pos, true);
        }
    }
}
