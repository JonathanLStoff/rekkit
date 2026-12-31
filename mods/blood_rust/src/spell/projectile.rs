use super::bazooka;
use super::effect::{Element, Modifier, SpellEffect};
use super::impact::{earth_proj, fire_proj, ice_proj, living, simple_shot, wind_proj};
use super::paradigm::Caster;
use super::simple::Throw;
use crate::world::{Act, Body, Cell, Pos, World};

pub const MAX_AGE: u32 = 600;

const SHOOTER_GRACE: u32 = 5;

const SPEED: f64 = 1.2;

const SPREAD: f64 = 0.0075;

const EYE: f64 = 1.62;

const REACH: f64 = 0.3;

const NUDGE: f64 = 1e-6;

const AIR: &str = "minecraft:air";

const FACES: [(u8, u8); 3] = [(4, 5), (0, 1), (2, 3)];

pub struct Hit<'a> {
    pub effect: &'a SpellEffect,

    pub body: Option<&'a Body>,

    pub tile: Option<(Pos, u8)>,

    pub motion: [f64; 3],
}

pub type Impact = fn(&Hit<'_>, &mut World<'_>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shooter {
    pub pos: [f64; 3],

    pub player: bool,
}

pub struct Tick<'a> {
    pub effect: &'a SpellEffect,

    pub pos: [f64; 3],

    pub blocks_broken: u32,

    pub silk: bool,

    pub shooter: Option<Shooter>,
}

pub type Update = fn(&Tick<'_>, &mut World<'_>) -> u32;

pub struct Shot {
    pub pos: [f64; 3],

    pub motion: [f64; 3],

    pub age: u32,

    life: u32,

    pub shooter: u32,

    pub damage: f32,

    pub silk: bool,

    pub blocks_broken: u32,

    pub spawned: Vec<Shot>,

    simple: Option<simple_shot::Shot>,
    impacts: Vec<(SpellEffect, Impact)>,
    updates: Vec<(SpellEffect, Update)>,
}

pub struct Step {
    pub ended: bool,

    pub landed: Option<Landed>,
}

pub struct Landed {
    body: Option<Body>,
    tile: Option<(Pos, u8)>,
}

enum Part {
    Impact(Impact),
    Update(Update),

    Silk,
}

fn part(element: Element, modifier: Modifier) -> Option<Part> {
    Some(match (element, modifier) {
        (Element::Earth, Modifier::Default) => Part::Impact(earth_proj::default),
        (Element::Earth, Modifier::Defensive) => Part::Impact(earth_proj::defensive),
        (Element::Earth, Modifier::Offensive) => Part::Impact(earth_proj::offensive),
        (Element::Earth, Modifier::Environmental) => Part::Update(earth_proj::environmental),
        (Element::Fire, Modifier::Default) => Part::Impact(fire_proj::default),
        (Element::Fire, Modifier::Defensive) => Part::Impact(fire_proj::defensive),
        (Element::Fire, Modifier::Offensive) => Part::Impact(fire_proj::offensive),
        (Element::Fire, Modifier::Environmental) => Part::Update(fire_proj::environmental),
        (Element::Ice, Modifier::Default) => Part::Impact(ice_proj::default),
        (Element::Ice, Modifier::Defensive) => Part::Impact(ice_proj::defensive),
        (Element::Ice, Modifier::Offensive) => Part::Impact(ice_proj::offensive),
        (Element::Ice, Modifier::Environmental) => Part::Update(ice_proj::environmental),
        (Element::Wind, Modifier::Default) => Part::Impact(wind_proj::default),
        (Element::Wind, Modifier::Defensive) => Part::Silk,
        (Element::Wind, Modifier::Offensive) => Part::Impact(wind_proj::offensive),
        (Element::Wind, Modifier::Environmental) => Part::Update(wind_proj::environmental),
    })
}

pub(crate) fn gauss(random: &mut dyn FnMut() -> f64) -> f64 {
    loop {
        let v1 = 2.0 * random() - 1.0;
        let v2 = 2.0 * random() - 1.0;
        let s = v1 * v1 + v2 * v2;
        if s < 1.0 && s != 0.0 {
            return v1 * (-2.0 * s.ln() / s).sqrt();
        }
    }
}

pub fn launch(effects: &[SpellEffect], caster: &Caster, random: &mut dyn FnMut() -> f64) -> Shot {
    let (pos, motion) = fly(caster, SPEED, 1.0, [0.0, 0.0], random);
    let mut damage = 1.0_f32;
    let mut silk = false;
    let mut impacts = Vec::new();
    let mut updates = Vec::new();
    for effect in effects {
        match (effect.element, effect.modifier) {
            (Element::Fire, Modifier::Default) | (Element::Ice, Modifier::Default) => {
                damage += f32::from(effect.levels.potency);
            }
            (Element::Wind, Modifier::Defensive) => silk = true,
            _ => {}
        }
        match part(effect.element, effect.modifier) {
            Some(Part::Impact(impact)) => impacts.push((*effect, impact)),
            Some(Part::Update(update)) => updates.push((*effect, update)),
            Some(Part::Silk) | None => {}
        }
    }
    Shot {
        pos,
        motion,
        age: 0,
        life: MAX_AGE,
        shooter: caster.body,
        damage,
        silk,
        blocks_broken: 0,
        spawned: Vec::new(),
        simple: None,
        impacts,
        updates,
    }
}

pub fn throw(
    throw: Throw,
    caster: &Caster,
    speed: f64,
    inaccuracy: f64,
    random: &mut dyn FnMut() -> f64,
) -> Shot {
    let (mut pos, motion) = fly(caster, speed, inaccuracy, throw.offset, random);
    pos[1] += throw.rise;
    Shot {
        pos,
        motion,
        age: 0,
        life: throw.life,
        shooter: caster.body,
        damage: 0.0,
        silk: false,
        blocks_broken: 0,
        spawned: Vec::new(),
        simple: Some(throw.shot),
        impacts: Vec::new(),
        updates: Vec::new(),
    }
}

fn fly(
    caster: &Caster,
    speed: f64,
    inaccuracy: f64,
    offset: [f64; 2],
    random: &mut dyn FnMut() -> f64,
) -> ([f64; 3], [f64; 3]) {
    let [lx, ly, lz] = caster.look;
    let yaw = (-lx).atan2(lz);
    let [x, y, z] = caster.at;
    let pos = [x - yaw.cos() * 0.16, y + EYE - 0.2, z - yaw.sin() * 0.16];
    let yaw = yaw + offset[0].to_radians();

    let pitch = (-ly).clamp(-1.0, 1.0).asin() + offset[1].to_radians();
    let mut motion = [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ];
    for v in &mut motion {
        *v = (*v + gauss(random) * SPREAD * inaccuracy) * speed;
    }
    (pos, motion)
}

pub fn step(shot: &mut Shot, shooter: Option<Shooter>, world: &mut World<'_>) -> Step {
    for (effect, update) in &shot.updates {
        let tick = Tick {
            effect,
            pos: shot.pos,
            blocks_broken: shot.blocks_broken,
            silk: shot.silk,
            shooter,
        };
        shot.blocks_broken += update(&tick, world);
    }
    let mut ended = shot.age > shot.life;
    let mut landed = None;
    shot.age += 1;
    let start = shot.pos;
    if let (Some(simple), 2) = (shot.simple, shot.age) {
        simple_shot::fired(simple, start, shot.motion, world);
    }
    let end = std::array::from_fn(|a| start[a] + shot.motion[a]);
    match landing(shot, start, end, world) {
        Some(Landing::Body(body)) if body.id == shot.shooter => {}
        Some(Landing::Body(body)) => {
            if let Some(simple) = shot.simple {
                if !bazooka_body(shot, simple, &body, start, world) {
                    let blow = simple_shot::Blow {
                        motion: shot.motion,
                        from: start,
                        mover: mover(shot, shooter),
                        shooter: shot.shooter,
                    };
                    simple_shot::hit(simple, start, Some(&body), blow, world);
                }
            } else {
                world.act(Act::Hurt {
                    body: body.id,
                    amount: shot.damage,
                    cause: "player",
                    by: Some(shot.shooter),
                });
                landed = Some(Landed {
                    body: Some(body),
                    tile: None,
                });
            }
            ended = true;
        }
        Some(Landing::Tile(pos, side, at)) => {
            match shot.simple {
                Some(simple_shot::Shot::BazookaShard { bounces }) => {
                    let axis = match side {
                        0 | 1 => 1,
                        2 | 3 => 2,
                        _ => 0,
                    };
                    shot.motion[axis] = -shot.motion[axis];
                    blast(shot, start, bazooka::SHARD_BLAST, world);
                    shot.simple = Some(simple_shot::Shot::BazookaShard {
                        bounces: bounces + 1,
                    });
                    shot.pos = std::array::from_fn(|a| start[a] + shot.motion[a]);
                    return Step {
                        ended: ended || bounces >= bazooka::SHARD_RICOCHETS,
                        landed,
                    };
                }
                Some(simple_shot::Shot::BazookaMain) => {
                    blast(shot, start, bazooka::MAIN_BLAST, world);
                    shards(shot, start, world);
                    return Step {
                        ended: true,
                        landed,
                    };
                }
                _ => {}
            }
            if let Some(simple) = shot.simple {
                let blow = simple_shot::Blow {
                    motion: shot.motion,
                    from: start,
                    mover: mover(shot, shooter),
                    shooter: shot.shooter,
                };
                simple_shot::hit(simple, at, None, blow, world);
            } else {
                landed = Some(Landed {
                    body: None,
                    tile: Some((pos, side)),
                });
            }
            ended = true;
        }
        None => {}
    }
    shot.pos = end;
    Step { ended, landed }
}

pub fn land(shot: &Shot, landed: &Landed, index: usize, world: &mut World<'_>) -> bool {
    let Some((effect, impact)) = shot.impacts.get(index) else {
        return false;
    };
    let hit = Hit {
        effect,
        body: landed.body.as_ref(),
        tile: landed.tile,
        motion: shot.motion,
    };
    impact(&hit, world);
    true
}

fn mover(shot: &Shot, shooter: Option<Shooter>) -> Option<u32> {
    shooter.filter(|s| s.player).map(|_| shot.shooter)
}

fn bazooka_body(
    shot: &mut Shot,
    simple: simple_shot::Shot,
    body: &Body,
    at: [f64; 3],
    world: &mut World<'_>,
) -> bool {
    match simple {
        simple_shot::Shot::BazookaMain => {
            blast(shot, at, bazooka::MAIN_BLAST, world);
            if living(body) {
                shards(shot, at, world);
            }
        }
        simple_shot::Shot::BazookaShard { .. } => {
            let die = (world.view.random() * 6.0) as u32 + 1;
            world.act(Act::Hurt {
                body: body.id,
                amount: (bazooka::SHARD_DAMAGE + die.min(6)) as f32,
                cause: "player",
                by: Some(shot.shooter),
            });
            blast(shot, at, bazooka::SHARD_BLAST, world);
        }
        _ => return false,
    }
    true
}

fn blast(shot: &Shot, at: [f64; 3], power: f32, world: &mut World<'_>) {
    world.act(Act::Explode {
        at,
        power,
        breaks: false,
        by: Some(shot.shooter),
    });
}

fn shards(shot: &mut Shot, at: [f64; 3], world: &mut World<'_>) {
    for _ in 0..bazooka::SHARDS {
        let motion = std::array::from_fn(|_| {
            (world.view.random() - world.view.random()) * bazooka::SHARD_SPEED
        });
        shot.spawned.push(Shot {
            pos: at,
            motion,
            age: 0,
            life: MAX_AGE,
            shooter: shot.shooter,
            damage: 0.0,
            silk: false,
            blocks_broken: 0,
            spawned: Vec::new(),
            simple: Some(simple_shot::Shot::BazookaShard { bounces: 0 }),
            impacts: Vec::new(),
            updates: Vec::new(),
        });
    }
}

enum Landing {
    Body(Body),

    Tile(Pos, u8, [f64; 3]),
}

fn landing(shot: &Shot, start: [f64; 3], end: [f64; 3], world: &mut World<'_>) -> Option<Landing> {
    let lo: [f64; 3] = std::array::from_fn(|a| start[a].min(end[a]));
    let hi: [f64; 3] = std::array::from_fn(|a| start[a].max(end[a]));
    let bodies = world.view.bodies(
        std::array::from_fn(|a| lo[a] - 1.0),
        std::array::from_fn(|a| hi[a] + 1.0),
    );
    let mut best_t = f64::INFINITY;
    let mut best_body = None;
    for body in bodies {
        if !body.solid() || (body.id == shot.shooter && shot.age < SHOOTER_GRACE) {
            continue;
        }
        let half = body.size[0] / 2.0;
        let p = body.pos;
        let box_lo = [p[0] - half - REACH, p[1] - REACH, p[2] - half - REACH];
        let box_hi = [
            p[0] + half + REACH,
            p[1] + body.size[1] + REACH,
            p[2] + half + REACH,
        ];
        if let Some((t, _)) = enter(start, end, box_lo, box_hi) {
            if t < best_t {
                best_t = t;
                best_body = Some(body);
            }
        }
    }
    let tile = tile_on(start, end, lo, hi, world);
    let wall_t = tile.map_or(f64::INFINITY, |(_, _, t)| t);
    if let Some(body) = best_body.filter(|_| best_t <= wall_t) {
        return Some(Landing::Body(body));
    }
    let (pos, side, t) = tile?;
    Some(Landing::Tile(pos, side, before(start, end, t)))
}

fn before(start: [f64; 3], end: [f64; 3], t: f64) -> [f64; 3] {
    let back = t - NUDGE;
    std::array::from_fn(|a| start[a] + back * (end[a] - start[a]))
}

fn tile_on(
    start: [f64; 3],
    end: [f64; 3],
    lo: [f64; 3],
    hi: [f64; 3],
    world: &mut World<'_>,
) -> Option<(Pos, u8, f64)> {
    let from: Pos = lo.map(|v| v.floor() as i32);
    let to: Pos = hi.map(|v| v.floor() as i32);
    let mut best_t = f64::INFINITY;
    let mut best = None;
    for (pos, cell) in world.cells_in(from, to, from).cells {
        if !stops(&cell) {
            continue;
        }
        let min = pos.map(f64::from);
        let max = min.map(|v| v + 1.0);
        if let Some((t, side)) = enter(start, end, min, max) {
            if t < best_t {
                best_t = t;
                best = Some((pos, side, t));
            }
        }
    }
    best
}

fn stops(cell: &Cell) -> bool {
    if cell.fluid {
        return cell.source;
    }
    cell.id != AIR && !cell.replaceable
}

fn enter(start: [f64; 3], end: [f64; 3], lo: [f64; 3], hi: [f64; 3]) -> Option<(f64, u8)> {
    let mut t_in = f64::NEG_INFINITY;
    let mut t_out = 1.0_f64;
    let mut side = 0;
    for axis in 0..3 {
        let delta = end[axis] - start[axis];
        if delta == 0.0 {
            if start[axis] < lo[axis] || start[axis] > hi[axis] {
                return None;
            }
            continue;
        }
        let mut near = (lo[axis] - start[axis]) / delta;
        let mut far = (hi[axis] - start[axis]) / delta;

        let mut face = FACES[axis].0;
        if near > far {
            std::mem::swap(&mut near, &mut far);
            face = FACES[axis].1;
        }
        if near > t_in {
            t_in = near;
            side = face;
        }
        t_out = t_out.min(far);
    }
    (t_in >= 0.0 && t_in <= t_out).then_some((t_in, side))
}
