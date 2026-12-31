<<<<<<< HEAD
=======
use rustbm::blasts::Pos;
use rustbm::blasts::flying_block::{Check, Fate, FlyingBlock, Landing, Pre, impact_damage};
use rustbm::fragment::Scene;
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
use mod_api::*;
use rekkit_hooks::{Game, Stack};
use rustbm::blasts::Pos;
use rustbm::blasts::flying_block::{Check, Fate, FlyingBlock, Landing, Pre, impact_damage};
use rustbm::fragment::Scene;

use super::fragment::Engine;
use super::movers::{self, Look, Mover, MoverData, Step};

const HALF: f64 = 0.49;

const HEIGHT: f64 = 0.98;

const MULTIBLOCK: &str = "rustbm:multiblock_filler";

const PISTON: &str = "minecraft:moving_piston";

const MOVING_FLUIDS: [&str; 2] = ["minecraft:flowing_water", "minecraft:flowing_lava"];

const FLUIDS: [&str; 4] = [
    "minecraft:water",
    "minecraft:lava",
    "minecraft:flowing_water",
    "minecraft:flowing_lava",
];

pub(super) const DAMAGE: &str = "minecraft:falling_block";

fn id_of(name: &str) -> &str {
    name.split('[').next().unwrap_or(name)
}

fn check(host: &dyn ServerHost, name: &str) -> Check {
    let Some(state) = host.block_state_id(name) else {
        return Check::default();
    };
    if host.block_states().is_air(state).unwrap_or(true) {
        return Check::default();
    }
    let id = id_of(name);
    Check {
        listed: true,
        multiblock: id == MULTIBLOCK,
        piston: id == PISTON,
        moving_fluid: MOVING_FLUIDS.contains(&id),
    }
}

fn faces(at: [f64; 3], axis: usize, sign: f64) -> [[f64; 3]; 4] {
    let [b, c] = match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    };
    let lead = if axis == 1 {
        at[1] + if sign < 0.0 { 0.0 } else { HEIGHT }
    } else {
        at[axis] + sign * HALF
    };
    let span = |i: usize| if i == 1 { [0.0, HEIGHT] } else { [-HALF, HALF] };
    let mut out = [[0.0; 3]; 4];
    let mut n = 0;
    for u in span(b) {
        for v in span(c) {
            let mut p = at;
            p[axis] = lead;
            p[b] = at[b] + u;
            p[c] = at[c] + v;
            out[n] = p;
            n += 1;
        }
    }
    out
}

fn sweep(scene: &Engine, at: [f64; 3], motion: [f64; 3]) -> ([f64; 3], [bool; 3]) {
    let mut travel = [0.0; 3];
    let mut stopped = [false; 3];
    let mut at = at;
    for axis in [1, 0, 2] {
        let reach = motion[axis].abs();
        if reach == 0.0 {
            continue;
        }
        let sign = motion[axis].signum();
        let mut free = reach;
        for start in faces(at, axis, sign) {
            let mut end = start;
            end[axis] += sign * reach;
            if let Some(hit) = scene.ray(start, end) {
                free = free.min((hit.point[axis] - start[axis]).abs());
            }
        }
        stopped[axis] = free < reach;
        travel[axis] = sign * free;
        at[axis] += travel[axis];
    }
    (travel, stopped)
}

fn push_out_of_blocks(scene: &Engine, at: [f64; 3]) -> [f64; 3] {
    let mut mid = [at[0], at[1] + HEIGHT / 2.0, at[2]];
    let cell = mid.map(|c| c.floor() as i32);
    if scene.block(cell).is_none() {
        return at;
    }
    let mut best: Option<(f64, usize, f64, i32)> = None;
    for axis in [0, 2] {
        for dir in [-1, 1] {
            let mut next = cell;
            next[axis] += dir;
            if scene.block(next).is_some() {
                continue;
            }
            let edge = f64::from(cell[axis] + i32::from(dir > 0));
            let dist = (mid[axis] - edge).abs();
            if best.is_none_or(|(d, ..)| dist < d) {
                best = Some((dist, axis, edge, dir));
            }
        }
    }
    match best {
        Some((_, axis, edge, dir)) => {
            mid[axis] = edge + f64::from(dir) * HALF;
            [mid[0], at[1], mid[2]]
        }
        None => at,
    }
}

pub(super) fn step(
    block: &mut FlyingBlock,
    collided: &mut bool,
    name: &str,
    pos: &mut [f64; 3],
    motion: &mut [f64; 3],
    scene: &Engine,
    impacts: &mut Vec<(u32, i32)>,
) -> Step {
    match block.before_move(check(scene.host(), name), pos[1], motion[1], *collided) {
        Pre::Lost => return Step::Gone,
        Pre::Move { motion_y, push_out } => {
            motion[1] = motion_y;
            if push_out {
                let [x, _, z] = push_out_of_blocks(scene, *pos);
                pos[0] = x;
                pos[2] = z;
            }
        }
    }
    let falling = motion[1] < 0.0;
    let (travel, stopped) = sweep(scene, *pos, *motion);
    for axis in 0..3 {
        pos[axis] += travel[axis];
        if stopped[axis] {
            motion[axis] = 0.0;
        }
    }
    *collided = stopped.iter().any(|s| *s);
    let fluid = FLUIDS.contains(&id_of(name));
    let lo = [pos[0] - HALF, pos[1], pos[2] - HALF];
    let hi = [pos[0] + HALF, pos[1] + HEIGHT, pos[2] + HALF];
    for body in scene.bodies(lo, hi) {
        if let Some(damage) = impact_damage(body.living, fluid, *motion) {
            impacts.push((body.id, damage));
        }
    }
    match block.after_move(*pos, stopped[1] && falling) {
        Fate::Fly => Step::Fly,
        Fate::Land(landing) => Step::Land(landing),
    }
}

pub(super) fn land(game: &mut Game, landing: &Landing, name: &str) {
    let pos = landing.pos;
    let host: &dyn ServerHost = &*game.host;
    let Some(here) = game.level.block_state(host, pos) else {
        return;
    };
    let Some(state) = host.block_state_id(name) else {
        return;
    };
    let free = host.block_states().is_air(here).unwrap_or(true)
        || host.block_states().replaceable(here).unwrap_or(false);
    if free {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = game.level.set_block(game.host, pos, state, flags);
    } else {
        let stack = Stack {
            item: id_of(name).to_string(),
            count: 1,
            damage: 0,
            extra: None,
        };
        game.pop_resource(pos, stack);
    }
}

pub(super) fn lift(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    motion: [f64; 3],
    spin: [f32; 2],
    gravity: f32,
) {
    let ro: &dyn ServerHost = &*host;
    let Some(state) = level.block_state(ro, pos) else {
        return;
    };
    if ro.block_states().is_air(state).unwrap_or(true) {
        return;
    }
    let Some(name) = ro.block_state_string(state) else {
        return;
    };
    let block = FlyingBlock::new(
        id_of(&name).to_string(),
        i32::from(state.ordinal()),
        gravity,
        spin,
    );
    let at = [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]),
        f64::from(pos[2]) + 0.5,
    ];
    Game::at(host, level).set_block(pos, "minecraft:air");
    let data = MoverData::Flying {
        block,
        collided: false,
    };
    movers::spawn(
        host,
        level,
        Mover::new(Look::Block(name), at, motion, [0.0; 2], data),
    );
}
