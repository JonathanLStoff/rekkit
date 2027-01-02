//! The world overlays (`WorldOverlayRenderer`, spec section 10): the mob spawn overlay (`moboverlay`, F7) and the chunk
//! bounds (`chunkoverlay`, F9, three states). Each key toggles on its press (`ClientHandler.toggleMobOverlay`, `toggleChunkOverlay`).

use mod_api::*;
use nei::NAMESPACE;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

/// The spawn spots are scanned this many client ticks apart and kept in between.
const EVERY: u64 = 10;
/// Java `renderMobSpawnOverlay`: 16 blocks each way in x and z, and 16 up and down in y.
const REACH: i32 = 16;
/// Red, alpha 1 (`GL11.glColor4f(1, 0, 0, 1)`).
const RED: u32 = 0xff_ff_00_00;

static MOB_ON: AtomicBool = AtomicBool::new(false);
static CHUNK_MODE: AtomicU8 = AtomicU8::new(0);
/// Ticks since the spawn spots were scanned; starts due, so a turned-on overlay is scanned at once.
static AGE: AtomicU64 = AtomicU64::new(EVERY);
static SPOTS: Mutex<Vec<WorldLine>> = Mutex::new(Vec::new());

pub fn register_keys(r: &mut dyn Registrar) {
    for (id, label, key) in [
        ("moboverlay", "Mob Spawn Overlay", "key.keyboard.f7"),
        ("chunkoverlay", "Chunk Borders", "key.keyboard.f9"),
    ] {
        r.register_key_mapping(
            KeyRegistration::new(id, key)
                .label(label)
                .category("key.categories.not_enough_items"),
        );
    }
}

/// Client tick: takes the key presses and, every `EVERY` ticks while the mob overlay is on, scans the spawn spots.
pub fn tick(host: &mut dyn ClientHost) {
    if host.consume_click(NAMESPACE, "moboverlay") {
        let on = !MOB_ON.load(Ordering::Relaxed);
        MOB_ON.store(on, Ordering::Relaxed);
        AGE.store(EVERY, Ordering::Relaxed);
        if !on {
            SPOTS.lock().map(|mut spots| spots.clear()).ok();
        }
    }
    if host.consume_click(NAMESPACE, "chunkoverlay") {
        CHUNK_MODE.store(
            (CHUNK_MODE.load(Ordering::Relaxed) + 1) % 3,
            Ordering::Relaxed,
        );
    }
    if !MOB_ON.load(Ordering::Relaxed) {
        return;
    }
    let age = AGE.load(Ordering::Relaxed);
    if age < EVERY {
        AGE.store(age + 1, Ordering::Relaxed);
        return;
    }
    AGE.store(0, Ordering::Relaxed);
    let spots = scan(&*host);
    if let Ok(mut kept) = SPOTS.lock() {
        *kept = spots;
    }
}

/// From `render_level_stage`: draws the kept spawn spots and the chunk bounds once per view, after the level.
pub fn render(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !matches!(event.stage, RenderLevelStage::AfterLevel) {
        return;
    }
    let mut lines = Vec::new();
    if MOB_ON.load(Ordering::Relaxed)
        && let Ok(kept) = SPOTS.lock()
    {
        lines.extend_from_slice(&kept);
    }
    let mode = CHUNK_MODE.load(Ordering::Relaxed);
    if mode != 0 {
        lines.extend(chunk_lines(host, mode));
    }
    if !lines.is_empty() {
        // shortcut: one call per view; a batch over the view's capacity is refused whole, so a very
        // large scan can drop the overlay for that frame. Upgrade: split the lines over several calls.
        let _ = event.draw.lines(&lines);
    }
}

/// The client's level, its lowest y and height, and the local player's position.
fn place(host: &dyn ClientHost) -> Option<(LevelRef, (i32, i32), [f64; 3])> {
    let level = host.client_session().client_level()?;
    let height = level.height(host)?;
    let at = host.local_player()?.entity().position(host)?;
    Some((level, height, at))
}

/// Java `renderMobSpawnOverlay`: a red X on each floor block where a hostile mob can stand: no light
/// from blocks (block light 0 is the game's rule for monsters) and a floor, with the 0.6 by 1.8 box above it clear.
// shortcut: the floor test is a solid collision under the spot, not the original's spawn-list check (`yp.a`),
// and liquids are not checked, upgrade: the spawn rules of this game.
fn scan(host: &dyn ClientHost) -> Vec<WorldLine> {
    let Some((level, (min_y, height), at)) = place(host) else {
        return Vec::new();
    };
    let (x1, z1) = (at[0].floor() as i32, at[2].floor() as i32);
    let top = min_y + height;
    let y1 = (at[1].floor() as i32).clamp(min_y + REACH, top - REACH);
    let mut out = Vec::new();
    for x in x1 - REACH..=x1 + REACH {
        for z in z1 - REACH..=z1 + REACH {
            for y in y1 - REACH..y1 + REACH {
                if level.brightness(host, LightLayer::Block, [x, y, z]) != Some(0) {
                    continue;
                }
                let (fx, fy, fz) = (x as f64, y as f64, z as f64);
                let floor = level.has_collisions(host, [fx, fy - 1.0, fz, fx + 1.0, fy, fz + 1.0]);
                if floor != Some(true) {
                    continue;
                }
                let body = [fx + 0.2, fy + 0.01, fz + 0.2, fx + 0.8, fy + 1.8, fz + 0.8];
                let blocked = level.has_collisions(host, body) != Some(false);
                let occupied = level
                    .entities_in(
                        host,
                        [body[0], body[1], body[2]],
                        [body[3], body[4], body[5]],
                    )
                    .is_none_or(|found| !found.is_empty());
                if blocked || occupied {
                    continue;
                }
                let y = fy + 0.001;
                out.push(line([fx, y, fz], [fx + 1.0, y, fz + 1.0], RED));
                out.push(line([fx + 1.0, y, fz], [fx, y, fz + 1.0], RED));
            }
        }
    }
    out
}

fn line(from: [f64; 3], to: [f64; 3], color: u32) -> WorldLine {
    WorldLine::new(from, to, color, 1.5, WorldDepth::Tested)
}

/// ARGB from Java's colour components (0 to 1).
fn argb(r: f64, g: f64, b: f64, a: f64) -> u32 {
    let byte = |v: f64| (v * 255.0).round() as u32;
    (byte(a) << 24) | (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

/// Java `renderChunkBounds`: the chunk edges of the 9 by 9 chunks around the player (mode 1), and in mode 2 a green
/// block grid over the player's own chunk. The 128-block column (32 in mode 2) is centred on the player and clamped to the level.
fn chunk_lines(host: &dyn ClientHost, mode: u8) -> Vec<WorldLine> {
    let Some((_, (min_y, height), at)) = place(host) else {
        return Vec::new();
    };
    let top = (min_y + height) as f64;
    let (cxp, czp) = (at[0].floor() as i32 >> 4, at[2].floor() as i32 >> 4);
    let column = |span: f64| {
        let mut y1 = (at[1] - span / 2.0).floor();
        let mut y2 = y1 + span;
        if y1 < min_y as f64 {
            y1 = min_y as f64;
            y2 = min_y as f64 + span;
        }
        if y1 > top {
            y2 = top;
            y1 = y2 - span;
        }
        (y1, y2)
    };
    let mut out = Vec::new();
    for cx in -4..=4i32 {
        for cz in -4..=4i32 {
            let x1 = ((cxp + cx) << 4) as f64;
            let z1 = ((czp + cz) << 4) as f64;
            let (x2, z2) = (x1 + 16.0, z1 + 16.0);
            let (y1, y2) = column(128.0);
            let dist = 1.5f64.powi(-(cx * cx + cz * cz));
            let color = argb(0.9, 0.0, 0.0, dist);
            // Java draws each chunk's edges on its outer corners only.
            if cx >= 0 && cz >= 0 {
                out.push(line([x2, y1, z2], [x2, y2, z2], color));
            }
            if cx >= 0 && cz <= 0 {
                out.push(line([x2, y1, z1], [x2, y2, z1], color));
            }
            if cx <= 0 && cz >= 0 {
                out.push(line([x1, y1, z2], [x1, y2, z2], color));
            }
            if cx <= 0 && cz <= 0 {
                out.push(line([x1, y1, z1], [x1, y2, z1], color));
            }
            if mode == 2 && cx == 0 && cz == 0 {
                out.extend(own_chunk_grid(x1, z1, column(32.0)));
            }
        }
    }
    out
}

/// Java `renderChunkBounds` mode 2: the green grid in the player's chunk, one square per block level and a line per block at the corners.
fn own_chunk_grid(x1: f64, z1: f64, (y1, y2): (f64, f64)) -> Vec<WorldLine> {
    let (x2, z2) = (x1 + 16.0, z1 + 16.0);
    let green = argb(0.0, 0.9, 0.0, 0.4);
    let mut out = Vec::new();
    let mut y = y1.trunc();
    while y <= y2 {
        out.push(line([x2, y, z1], [x2, y, z2], green));
        out.push(line([x1, y, z1], [x1, y, z2], green));
        out.push(line([x1, y, z2], [x2, y, z2], green));
        out.push(line([x1, y, z1], [x2, y, z1], green));
        y += 1.0;
    }
    for h in 1..=15 {
        let h = h as f64;
        out.push(line([x1 + h, y1, z1], [x1 + h, y2, z1], green));
        out.push(line([x1 + h, y1, z2], [x1 + h, y2, z2], green));
        out.push(line([x1, y1, z1 + h], [x1, y2, z1 + h], green));
        out.push(line([x2, y1, z1 + h], [x2, y2, z1 + h], green));
    }
    out
}
