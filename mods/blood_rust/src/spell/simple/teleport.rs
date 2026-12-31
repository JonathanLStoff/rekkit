use super::{fizz, Throw};
use crate::spell::impact::simple_shot::Shot;
use crate::spell::paradigm::Caster;
use crate::world::{Act, Body, Cell, Class, World};

pub const ENERGY: [u32; 4] = [500, 300, 500, 1000];

const DISTANCE: f64 = 128.0;

const PLAYER: [f64; 3] = [0.6, 1.8, 0.6];

const PORTAL: &str = "portal";

fn living(body: &Body) -> bool {
    matches!(body.class, Class::Player | Class::Mob)
}

fn solid(cell: &Cell) -> bool {
    !cell.fluid && !cell.replaceable && cell.id != "minecraft:air"
}

fn landing(world: &World<'_>, size: [f64; 3], to: [f64; 3]) -> Option<[f64; 3]> {
    let [x, y0, z] = to;
    let (i, k) = (x.floor() as i32, z.floor() as i32);
    let start = y0.floor() as i32;
    world.view.block([i, start, k])?;
    let mut j = start;
    loop {
        if j <= 0 {
            return None;
        }
        if solid(&world.view.block([i, j - 1, k])?) {
            break;
        }
        j -= 1;
    }
    let y = y0 - f64::from(start - j);
    let [w, h, d] = size;
    let lo = [x - w / 2.0, y, z - d / 2.0];
    let hi = [x + w / 2.0, y + h, z + d / 2.0];
    let min = lo.map(|v| v.floor() as i32);
    let max = hi.map(|v| v.ceil() as i32 - 1);
    for bx in min[0]..=max[0] {
        for by in min[1]..=max[1] {
            for bz in min[2]..=max[2] {
                let cell = world.view.block([bx, by, bz])?;
                if solid(&cell) || cell.fluid {
                    return None;
                }
            }
        }
    }
    Some([x, y, z])
}

fn portal_sparks(world: &mut World<'_>, at: [f64; 3], count: u32) {
    for _ in 0..count {
        let mut pos = at;
        for v in &mut pos {
            *v += (world.view.random() - world.view.random()) * 2.0;
        }
        let motion = [0.0; 3].map(|_| world.view.random());
        world.act(Act::Particles {
            name: PORTAL,
            at: pos,
            motion,
        });
    }
}

fn portal_path(world: &mut World<'_>, from: [f64; 3], to: [f64; 3], size: [f64; 3]) {
    for n in 0..128 {
        let t = f64::from(n) / 127.0;
        let mut at = [0.0; 3];
        for a in 0..3 {
            let spread = world.view.random();
            let off = if a == 1 {
                spread * size[1]
            } else {
                (spread - 0.5) * size[0] * 2.0
            };
            at[a] = from[a] + (to[a] - from[a]) * t + off;
        }
        let motion = [0.0; 3].map(|_| (world.view.random() - 0.5) * 0.2);
        world.act(Act::Particles {
            name: PORTAL,
            at,
            motion,
        });
    }
}

pub(crate) fn teleport_randomly(
    world: &mut World<'_>,
    body: u32,
    from: [f64; 3],
    size: [f64; 3],
    distance: f64,
) -> bool {
    for _ in 0..=100 {
        let to = [
            from[0] + (world.view.random() - 0.5) * distance,
            from[1] + (world.view.random() * distance).floor() - distance / 2.0,
            from[2] + (world.view.random() - 0.5) * distance,
        ];
        if let Some(at) = landing(world, size, to) {
            world.act(Act::Teleport { body, to: at });
            portal_path(world, from, at, size);
            return true;
        }
    }
    false
}

pub fn offensive_ranged(caster: &Caster, world: &mut World<'_>) -> Vec<Throw> {
    fizz(caster, world);
    vec![Throw::ahead(Shot::Teleport)]
}

pub fn offensive_melee(_caster: &Caster, _world: &mut World<'_>) -> Vec<Throw> {
    vec![Throw::ahead(Shot::TeleportOther)]
}

pub fn defensive(caster: &Caster, world: &mut World<'_>) {
    teleport_randomly(world, caster.body, caster.at, PLAYER, DISTANCE);
    portal_sparks(world, caster.at, 20);
}

pub fn environmental(caster: &Caster, world: &mut World<'_>) {
    let [x, y, z] = caster.at;
    let bodies = world
        .view
        .bodies([x - 3.0, y - 3.0, z - 3.0], [x + 4.0, y + 5.0, z + 4.0]);
    for body in bodies.iter().filter(|b| b.id != caster.body && living(b)) {
        teleport_randomly(world, body.id, body.pos, body.size, DISTANCE);
    }
    portal_sparks(world, caster.at, 32);
}
