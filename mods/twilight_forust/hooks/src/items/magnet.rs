use mod_api::*;
use rekkit_hooks::Game;
use std::collections::{HashSet, VecDeque};

pub const MAGNET: &str = "twilight_forust:ore_magnet";
const USE_TICKS: i32 = 72000;
const START_TICK: i32 = 10;
const RANGE: f64 = 32.0;
const STEP: f64 = 0.25;
const SPREAD: f64 = 10.0;
const VEIN_CAP: usize = 24;
const STONE: &str = "minecraft:stone";
const GROUND: [&str; 13] = [
    STONE,
    "minecraft:granite",
    "minecraft:diorite",
    "minecraft:andesite",
    "minecraft:deepslate",
    "minecraft:tuff",
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:rooted_dirt",
    "minecraft:podzol",
    "minecraft:mycelium",
    "minecraft:grass_block",
    "minecraft:gravel",
];
const RAYS: [(f64, f64); 9] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
    (-1.0, 1.0),
    (-1.0, 0.0),
    (-1.0, -1.0),
    (0.0, -1.0),
    (1.0, -1.0),
];

pub struct Magnet;

#[mod_api::horizon_part]
impl ItemPart for Magnet {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = USE_TICKS;
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        super::hold(host, event)
    }
}

pub fn tick(host: &mut dyn ServerHost, holder: PlayerRef) {
    let player = holder.uuid();
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, None);
    if game.main_hand().is_none_or(|s| s.item != MAGNET) {
        return;
    }
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let Some(left) = living.item_use_remaining(&*game.host) else {
        return;
    };
    let used = USE_TICKS - left;
    if left <= 0 || left >= USE_TICKS || used <= START_TICK {
        return;
    }
    let Some([eye, view]) = game.sight() else {
        return;
    };
    let yaw = (-view[0]).atan2(view[2]).to_degrees();
    let pitch = -view[1].clamp(-1.0, 1.0).asin().to_degrees();
    for (dy, dp) in RAYS {
        let dir = direction(yaw + dy * SPREAD, pitch + dp * SPREAD);
        if let Some(count) = pull_ray(&mut game, eye, dir) {
            game.damage_held(count as i32);
            return;
        }
    }
}

fn direction(yaw: f64, pitch: f64) -> [f64; 3] {
    let (yr, pr) = (yaw.to_radians(), pitch.to_radians());
    [-yr.sin() * pr.cos(), -pr.sin(), yr.cos() * pr.cos()]
}

pub(crate) fn pull_ray(game: &mut Game, eye: [f64; 3], dir: [f64; 3]) -> Option<usize> {
    let mut ground: Option<[i32; 3]> = None;
    let mut last = None;
    let steps = (RANGE / STEP) as i32;
    for n in 1..=steps {
        let t = f64::from(n) * STEP;
        let pos = [
            (eye[0] + dir[0] * t).floor() as i32,
            (eye[1] + dir[1] * t).floor() as i32,
            (eye[2] + dir[2] * t).floor() as i32,
        ];
        if last == Some(pos) {
            continue;
        }
        last = Some(pos);
        if ground.is_none() && is_ground(&game.native_block(pos)) {
            ground = Some(pos);
        }
        if is_ore(&game.native_block(pos)) {
            return ground.and_then(|open| pull_vein(game, pos, open));
        }
    }
    None
}

fn pull_vein(game: &mut Game, ore: [i32; 3], ground: [i32; 3]) -> Option<usize> {
    let vector = [ground[0] - ore[0], ground[1] - ore[1], ground[2] - ore[2]];
    if vector == [0, 0, 0] {
        return None;
    }
    let id = game.native_block(ore);
    let vein = flood(game, ore, &id);
    let mut moved = 0;
    for p in vein {
        let dest = [p[0] + vector[0], p[1] + vector[1], p[2] + vector[2]];
        let there = game.native_block(dest);
        if !(is_ground(&there) || is_air(&there)) {
            continue;
        }
        game.set_block(p, STONE);
        game.set_block(dest, &id);
        moved += 1;
    }
    (moved > 0).then_some(moved)
}

fn is_air(id: &str) -> bool {
    id.split('[').next() == Some("minecraft:air")
}

fn flood(game: &Game, start: [i32; 3], id: &str) -> Vec<[i32; 3]> {
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    let mut out = Vec::new();
    while let Some(p) = queue.pop_front() {
        if out.len() >= VEIN_CAP {
            break;
        }
        out.push(p);
        for d in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ] {
            let n = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            if !seen.contains(&n) && game.native_block(n) == id {
                seen.insert(n);
                queue.push_back(n);
            }
        }
    }
    out
}

fn is_ore(id: &str) -> bool {
    let base = id.split('[').next().unwrap_or(id);
    let name = base.rsplit(':').next().unwrap_or(base);
    name == "liveroot_block"
        || (name.split('_').any(|part| part == "ore") && !name.contains("coal"))
}

fn is_ground(id: &str) -> bool {
    GROUND.contains(&id.split('[').next().unwrap_or(id))
}
