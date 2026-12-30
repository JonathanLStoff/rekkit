//! The book over the auto enchanting table, and the letters that fly to it from the shelves.

use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};

use mod_api::*;
use ox::machines::autoenchantmenttable::{Known, REACH, flight};
use ox::machines::autoenchantmenttable_render::{Book, Pose};
use ox::machines::enchant_level::{HEIGHTS, columns};
use rekkit_hooks::model_box::{ModelBox, Quad, block_box};

use super::autoenchantmenttable::{lets_through, shelf};
use super::vacuumhopper::chance;

/// In the world the game's own sprites go by their name without its `minecraft:`.
const BOOK: &str = "entity/enchantment/enchanting_table_book";
const BOOK_ON_SCREEN: &str = "minecraft:entity/enchantment/enchanting_table_book";
const TOP: &str = "openblocks:block/autoenchantmenttable_top";
const BOTTOM: &str = "openblocks:block/autoenchantmenttable_bottom";
const SIDE: &str = "openblocks:block/autoenchantmenttable";
const PLAYER: &str = "minecraft:player";

struct Keys {
    table: BlockKey,
    letter: ParticleKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar, table: BlockKey) {
    let letter = r.particle_key("minecraft:enchant");
    let _ = KEYS.set(Keys { table, letter });
}

static BOOKS: LazyLock<Mutex<Known<[i32; 3], Book>>> = LazyLock::new(Mutex::default);

fn books() -> MutexGuard<'static, Known<[i32; 3], Book>> {
    BOOKS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A tick of the client's table at `pos`.
pub fn tick(host: &mut dyn ClientHost, pos: [i32; 3]) {
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let now = level.game_time(&*host).unwrap_or(0);
    let reader = reader(&*host, level, pos);
    let mut books = books();
    let book = books.ticking(pos, now);
    book.tick(reader, |n| (chance() * f64::from(n)) as i32);
}

/// Where the nearest player in reach stands, from the table's middle: east and south.
fn reader(host: &dyn ClientHost, level: LevelRef, pos: [i32; 3]) -> Option<[f64; 2]> {
    let middle = pos.map(|c| f64::from(c) + 0.5);
    let [low, high] = [-REACH, REACH].map(|by| middle.map(|c| c + by));
    let around = level.entities_in(host, low, high)?;
    let away = around.into_iter().filter_map(|entity| {
        let kind = entity.kind(host)?;
        if kind.id(host) != PLAYER {
            return None;
        }
        let at = entity.position(host)?;
        let away: [f64; 3] = std::array::from_fn(|i| at[i] - middle[i]);
        Some((away.iter().map(|v| v * v).sum::<f64>(), away))
    });
    let nearest = away
        .filter(|(far, _)| *far < REACH * REACH)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    nearest.map(|(_, [x, _, z])| [x, z])
}

fn book_faces(pose: &Pose) -> Vec<Quad> {
    let parts = pose.parts();
    let faces = parts.iter().flat_map(|part| {
        let faces = ModelBox::new(part.at, part.size, part.offset).quads();
        faces.map(|(corners, uv)| (corners.map(|corner| pose.place(part, corner)), uv))
    });
    faces.collect()
}

pub fn draw(event: &mut BlockEntitySubmitEvent<'_>) {
    let book = books().get(&event.pos).copied().unwrap_or_default();
    let pose = book.seen(event.draw.partial());
    for (corners, uv) in book_faces(&pose) {
        event.draw.quad(BOOK, corners, uv, 0x00FF_FFFF);
    }
}

/// The table and its book, for the side selectors.
pub fn faces(pos: Option<[i32; 3]>) -> Vec<(&'static str, Quad)> {
    let book = pos.and_then(|pos| books().get(&pos).copied());
    let pose = book.unwrap_or_default().seen(0.0);
    let sprites = [BOTTOM, TOP, SIDE, SIDE, SIDE, SIDE];
    let table = sprites
        .into_iter()
        .zip(block_box([0.0; 3], [1.0, 0.75, 1.0]));
    table
        .chain(
            book_faces(&pose)
                .into_iter()
                .map(|face| (BOOK_ON_SCREEN, face)),
        )
        .collect()
}

/// Letters fly to the table from the shelves that give it power (`randomDisplayTick`).
pub fn block_animate_tick(host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
    let Some(keys) = KEYS.get().filter(|keys| event.state.block() == keys.table) else {
        return;
    };
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let pos = event.pos;
    let from = [0.5, 2.0, 0.5];
    let from = std::array::from_fn(|i| f64::from(pos[i]) + from[i]);
    for column in columns() {
        if event.random.next_int_bound(16) != Ok(0) {
            continue;
        }
        for up in HEIGHTS {
            let at = |[x, z]: [i32; 2]| [pos[0] + x, pos[1] + up, pos[2] + z];
            if shelf(&*host, level, at(column.shelf)).is_none_or(|power| power <= 0.0) {
                continue;
            }
            if !lets_through(&*host, level, at(column.between)) {
                break;
            }
            let rolls = std::array::from_fn(|_| event.random.next_float());
            let [x, z] = column.shelf;
            let speed = flight([x, up, z], rolls);
            host.add_particle(&ParticleOptions::simple(keys.letter), from, speed);
        }
    }
}
