use crate::world::{Act, Active, Body, Class, Pos, World};

pub const DROWNING: &str = "drowning";
pub const BOOST: &str = "boost";
pub const PROJECTILE_PROTECT: &str = "projectile_protect";
pub const INHIBIT: &str = "inhibit";
pub const FLIGHT: &str = "flight";
pub const RECIPROCATION: &str = "reciprocation";
pub const FLAME_CLOAK: &str = "flame_cloak";
pub const ICE_CLOAK: &str = "ice_cloak";
pub const HEAVY_HEART: &str = "heavy_heart";
pub const FIRE_FUSE: &str = "fire_fuse";
pub const PLANAR_BINDING: &str = "planar_binding";
pub const SOUL_FRAY: &str = "soul_fray";
pub const SOUL_HARDEN: &str = "soul_harden";
pub const DEAF: &str = "deaf";
pub const FEATHER_FALL: &str = "feather_fall";
pub const DEMON_CLOAK: &str = "demon_cloak";
pub const AMPHIBIAN: &str = "amphibian";

pub const WATER_BREATHING: &str = "water_breathing";

pub const REGENERATION: &str = "regeneration";

pub const FIRE_RESISTANCE: &str = "fire_resistance";

pub const VANILLA: [&str; 3] = [WATER_BREATHING, REGENERATION, FIRE_RESISTANCE];

pub const READ: [&str; 20] = [
    DROWNING,
    BOOST,
    PROJECTILE_PROTECT,
    INHIBIT,
    FLIGHT,
    RECIPROCATION,
    FLAME_CLOAK,
    ICE_CLOAK,
    HEAVY_HEART,
    FIRE_FUSE,
    PLANAR_BINDING,
    SOUL_FRAY,
    SOUL_HARDEN,
    DEAF,
    FEATHER_FALL,
    DEMON_CLOAK,
    AMPHIBIAN,
    WATER_BREATHING,
    REGENERATION,
    FIRE_RESISTANCE,
];

const ICE: &str = "minecraft:ice";
const WATER: &str = "minecraft:water";
const FLOWING_WATER: &str = "minecraft:flowing_water";

const PROJECTILES: &[&str] = &[
    "arrow",
    "spectral_arrow",
    "egg",
    "ender_pearl",
    "experience_bottle",
    "fireball",
    "small_fireball",
    "dragon_fireball",
    "wither_skull",
    "potion",
    "splash_potion",
    "lingering_potion",
    "snowball",
    "trident",
    "llama_spit",
    "shulker_bullet",
];

fn find<'a>(active: &'a [Active], id: &str) -> Option<&'a Active> {
    active.iter().find(|a| a.id == id)
}

fn has(active: &[Active], id: &str) -> bool {
    find(active, id).is_some()
}

fn block_of(p: [f64; 3]) -> Pos {
    [
        p[0].floor() as i32,
        p[1].floor() as i32,
        p[2].floor() as i32,
    ]
}

pub fn tick(
    world: &mut World,
    body: &Body,
    active: &[Active],
    vy: f64,
    fire_safe: &dyn Fn(&Body) -> bool,
    ice_cursor: Option<Pos>,
) -> Option<Pos> {
    drown(world, body, active);
    feather_fall(world, body, active);
    projectile_protect(world, body, active);
    flame_cloak(world, body, active, fire_safe);
    let next = ice_cloak(world, body, active, ice_cursor);
    heavy_heart(world, body, active, vy);
    fire_fuse(world, body, active);
    next
}

fn drown(world: &mut World, body: &Body, active: &[Active]) {
    let Some(a) = find(active, DROWNING) else {
        return;
    };
    if has(active, WATER_BREATHING) {
        return;
    }
    let every = (20 / (a.amplifier + 1).max(1)).max(1);
    if world.tick.is_multiple_of(every as u64) {
        world.act(Act::Hurt {
            body: body.id,
            amount: 2.0,
            cause: "drowning",
            by: None,
        });

        if every < 20 {
            world.act(Act::ShortenInvulnerable {
                body: body.id,
                ticks: 20 - every,
            });
        }
    }
}

pub fn jump_power(boost: Option<i32>, heavy_heart: bool, power: f32) -> f32 {
    if heavy_heart {
        return 0.0;
    }
    power + boost.map_or(0.0, |level| 0.1 * (level + 2) as f32)
}

pub fn ground_speed(boost: Option<i32>, speed: f32) -> f32 {
    speed + boost.map_or(0.0, |level| 0.05 * (level + 1) as f32)
}

fn feather_fall(world: &mut World, body: &Body, active: &[Active]) {
    if has(active, FEATHER_FALL) && body.fall > 0.0 {
        world.act(Act::SetFall {
            body: body.id,
            distance: 0.0,
        });
    }
}

fn projectile_protect(world: &mut World, body: &Body, active: &[Active]) {
    let Some(a) = find(active, PROJECTILE_PROTECT) else {
        return;
    };

    let reach = f64::from((a.amplifier + 1) * 5 / 2);
    let [x, _, z] = block_of(body.pos);
    let centre = [f64::from(x), (body.pos[1] + 0.5).floor(), f64::from(z)];
    let min = centre.map(|c| c - 0.5 - reach);
    let max = centre.map(|c| c + 0.5 + reach);
    for other in world.view.bodies(min, max) {
        if other.id == body.id
            || other.class != Class::Other
            || !is_projectile(&other.kind)
            || (body.owner.is_some() && other.owner == body.owner)
        {
            continue;
        }
        let [vx, vy, vz] = other.motion;
        let delta = [0, 1, 2].map(|i| other.pos[i] - body.pos[i]);
        let speed = (vx * vx + vy * vy + vz * vz).sqrt();
        let dist = delta.iter().map(|d| d * d).sum::<f64>().sqrt();
        if speed == 0.0 || dist == 0.0 {
            continue;
        }
        let cos = (delta[0] * vx + delta[1] * vy + delta[2] * vz) / (dist * speed);

        if cos.acos() < std::f64::consts::PI * 3.0 / 4.0 {
            continue;
        }
        world.act(Act::SetMotion {
            body: other.id,
            motion: delta.map(|d| d / dist * speed),
        });
    }
}

fn is_projectile(kind: &str) -> bool {
    PROJECTILES.contains(&kind.strip_prefix("minecraft:").unwrap_or(kind))
}

fn flame_cloak(
    world: &mut World,
    body: &Body,
    active: &[Active],
    fire_safe: &dyn Fn(&Body) -> bool,
) {
    let Some(a) = find(active, FLAME_CLOAK) else {
        return;
    };
    let range = f64::from(a.amplifier) * 0.5;
    let [x, y, z] = body.pos;
    let near = world.view.bodies(
        [x - range, y - range, z - range],
        [x + range, y + range, z + range],
    );
    for other in near {
        if other.id != body.id && !fire_safe(&other) {
            world.act(Act::Ignite {
                body: other.id,
                seconds: 3,
            });
        }
    }
}

fn ice_cloak(
    world: &mut World,
    body: &Body,
    active: &[Active],
    cursor: Option<Pos>,
) -> Option<Pos> {
    let a = find(active, ICE_CLOAK)?;
    let h = a.amplifier + 1;
    let [x, y, z] = block_of(body.pos);
    let min = [x - h, y - 2, z - h];
    let max = [x + h, y, z + h];
    let scan = world.cells_in(min, max, cursor.unwrap_or(min));
    for (pos, cell) in scan.cells {
        if (cell.id == WATER || cell.id == FLOWING_WATER) && !world.set(pos, ICE) {
            return Some(pos);
        }
    }
    scan.next
}

fn heavy_heart(world: &mut World, body: &Body, active: &[Active], vy: f64) {
    let Some(a) = find(active, HEAVY_HEART) else {
        return;
    };
    let dec = 0.025 * f64::from(a.amplifier + 1);
    let mut drop = 0.0;
    if vy > -0.9 {
        drop += dec;
    }
    if body.class == Class::Player {
        drop += dec;
    }
    if drop > 0.0 {
        world.act(Act::Push {
            body: body.id,
            motion: [0.0, -drop, 0.0],
        });
    }
}

fn fire_fuse(world: &mut World, body: &Body, active: &[Active]) {
    if let Some(a) = find(active, FIRE_FUSE) {
        if a.ticks <= 2 {
            world.act(Act::Explode {
                at: body.pos,
                power: (a.amplifier + 1) as f32,
                breaks: false,
                by: None,
            });
        }
    }
}

pub fn flight(world: &mut World, body: &Body, active: &[Active], granted: bool) -> bool {
    let now = has(active, FLIGHT);
    if now || granted {
        world.act(Act::Fly {
            body: body.id,
            allowed: now,
        });
    }
    now
}

pub fn may_teleport(active: &[Active]) -> bool {
    !has(active, PLANAR_BINDING)
}

pub fn may_sacrifice_health(active: &[Active]) -> bool {
    !has(active, SOUL_FRAY)
}

pub fn reciprocate(world: &mut World, attacker: &Body, victim: &[Active], incoming: f32) {
    if let Some(a) = find(victim, RECIPROCATION) {
        world.act(Act::Hurt {
            body: attacker.id,
            amount: incoming / 2.0 * (a.amplifier + 1) as f32,
            cause: "reciprocation",
            by: None,
        });
    }
}

pub fn flame_retaliation(world: &mut World, attacker: &Body, victim: &[Active], fire_safe: bool) {
    let Some(a) = find(victim, FLAME_CLOAK) else {
        return;
    };
    if fire_safe {
        return;
    }
    world.act(Act::Hurt {
        body: attacker.id,
        amount: (2 * a.amplifier + 2) as f32,
        cause: "in_fire",
        by: None,
    });
    world.act(Act::Ignite {
        body: attacker.id,
        seconds: 3,
    });
}

pub fn regen_extra(active: &[Active]) -> f32 {
    let mut extra = 0.0;
    if let Some(a) = find(active, SOUL_HARDEN) {
        extra += 0.25 * (1 + a.amplifier) as f32;
    }
    if let Some(a) = find(active, SOUL_FRAY) {
        extra -= 0.25 * (1 + a.amplifier) as f32;
    }
    extra
}

pub fn next_cooldown(cooldown: i32, extra: f32, roll: f32) -> i32 {
    let bonus = if extra >= 0.0 {
        if roll < extra {
            1
        } else {
            0
        }
    } else if roll < -extra / 2.0 {
        -1
    } else {
        0
    };
    (cooldown - 1 - bonus).max(0)
}
