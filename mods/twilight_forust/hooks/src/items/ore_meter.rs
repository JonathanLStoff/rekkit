use mod_api::*;
use rekkit_hooks::Game;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub const ITEM: &str = "twilight_forust:ore_meter";
const RADIUS: i32 = 3;
const BOTTOM: i32 = -64;
const SECTIONS: i32 = 24;
const SECTIONS_PER_TICK: i32 = 8;
const PRINTED: usize = 8;
const STALE: Duration = Duration::from_secs(5);
const KINDS: [(&str, &[&str]); 11] = [
    (
        "Coal",
        &["minecraft:coal_ore", "minecraft:deepslate_coal_ore"],
    ),
    (
        "Iron",
        &["minecraft:iron_ore", "minecraft:deepslate_iron_ore"],
    ),
    (
        "Gold",
        &["minecraft:gold_ore", "minecraft:deepslate_gold_ore"],
    ),
    (
        "Diamond",
        &["minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"],
    ),
    (
        "Lapis",
        &["minecraft:lapis_ore", "minecraft:deepslate_lapis_ore"],
    ),
    (
        "Redstone",
        &["minecraft:redstone_ore", "minecraft:deepslate_redstone_ore"],
    ),
    ("Roots", &["twilight_forust:root_block"]),
    ("Ore Roots", &["twilight_forust:liveroot_block"]),
    ("Stone", &["minecraft:stone"]),
    ("Dirt", &["minecraft:dirt"]),
    ("Gravel", &["minecraft:gravel"]),
];

struct Job {
    player: u128,
    chunks: Vec<[i32; 2]>,
    next: usize,
    section: i32,
    counts: [u32; 11],
    touched: Instant,
}

static JOBS: Mutex<Vec<Job>> = Mutex::new(Vec::new());

pub(super) fn clear() {
    if let Ok(mut jobs) = JOBS.lock() {
        jobs.clear();
    }
}

pub struct Meter;

#[mod_api::horizon_part]
impl ItemPart for Meter {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if game.stack(event.stack).item != ITEM {
            return None;
        }
        let feet = game.feet()?;
        let cx = (feet[0].floor() as i32).div_euclid(16);
        let cz = (feet[2].floor() as i32).div_euclid(16);
        let mut jobs = JOBS.lock().ok()?;
        if let Some(index) = jobs.iter().position(|job| job.player == event.player) {
            if jobs[index].touched.elapsed() < STALE {
                return Some(InteractionResult::Success);
            }
            jobs.remove(index);
        }
        let chunks: Vec<[i32; 2]> = (-RADIUS..=RADIUS)
            .flat_map(move |dx| (-RADIUS..=RADIUS).map(move |dz| [cx + dx, cz + dz]))
            .collect();
        game.native_chat("Ore Meter!");
        game.native_chat(&format!("Metering chunk [{cx}, {cz}]"));
        jobs.push(Job {
            player: event.player,
            chunks,
            next: 0,
            section: 0,
            counts: [0; 11],
            touched: Instant::now(),
        });
        Some(InteractionResult::Success)
    }
}

pub fn tick(host: &mut dyn ServerHost, holder: PlayerRef) {
    let player = holder.uuid();
    let Ok(mut jobs) = JOBS.lock() else {
        return;
    };
    let Some(index) = jobs.iter().position(|job| job.player == player) else {
        return;
    };
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, None);
    jobs[index].touched = Instant::now();
    let done = step(&mut game, &mut jobs[index]);
    if done {
        jobs.remove(index);
    }
}

fn step(game: &mut Game<'_>, job: &mut Job) -> bool {
    let Some(&[cx, cz]) = job.chunks.get(job.next) else {
        report(game, job.counts);
        return true;
    };
    if job.section == 0 && !game.is_loaded([cx * 16, BOTTOM, cz * 16]) {
        job.next += 1;
        return false;
    }
    let end = (job.section + SECTIONS_PER_TICK).min(SECTIONS);
    for section in job.section..end {
        let y0 = BOTTOM + section * 16;
        for x in 0..16 {
            for z in 0..16 {
                for y in 0..16 {
                    let pos = [cx * 16 + x, y0 + y, cz * 16 + z];
                    if let Some(kind) = kind(&game.native_block(pos)) {
                        job.counts[kind] += 1;
                    }
                }
            }
        }
    }
    job.section = end;
    if end < SECTIONS {
        return false;
    }
    job.next += 1;
    job.section = 0;
    false
}

fn kind(id: &str) -> Option<usize> {
    KINDS.iter().position(|(_, ids)| ids.contains(&id))
}

fn report(game: &mut Game<'_>, counts: [u32; 11]) {
    let total: u32 = counts.iter().sum();
    for (i, (name, _)) in KINDS.iter().take(PRINTED).enumerate() {
        let percent = if total == 0 {
            0.0
        } else {
            f64::from(counts[i]) * 100.0 / f64::from(total)
        };
        game.native_chat(&format!("{name} - {} {percent:.1}%", counts[i]));
    }
}
