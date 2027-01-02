use crate::flight::{fizz, Kind, Shot};
use crate::{length, sub, unit, Sound, V3};
use rekkit_core::util::XorShift64;

pub const DART_EFFECT_TICKS: u32 = 160;

pub fn flail_damage(material: u32) -> u32 {
    4 + 2 * material
}

pub fn damage(shot: &Shot, target: V3, carried: u32) -> u32 {
    match shot.kind {
        Kind::Bullet => 25u32.saturating_sub(shot.air_ticks).clamp(1, 24),
        Kind::Pellet => (25.0 - length(sub(target, shot.origin)))
            .floor()
            .clamp(1.0, 20.0) as u32,
        Kind::Bolt => by_speed(shot, 4.0),
        Kind::Dart => 1,
        Kind::Javelin => {
            let plain = by_speed(shot, 3.0);
            if shot.critical {
                plain * 3 / 2 + 2
            } else {
                plain
            }
        }
        Kind::Spear | Kind::Knife | Kind::Flail => carried,
        Kind::Dynamite => 2,
        Kind::CannonBall => 30,
    }
}

fn by_speed(shot: &Shot, factor: f64) -> u32 {
    (f64::from(shot.speed() as f32) * factor).ceil() as u32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    Gone,

    Flies,

    Worn(u32),

    PulledBack,
}

pub fn after_hit(
    shot: &mut Shot,
    taken: bool,
    wear: Option<(u32, u32)>,
    rng: &mut XorShift64,
) -> After {
    match shot.kind {
        Kind::Bullet => After::Gone,
        Kind::Pellet if !taken => After::Flies,
        Kind::CannonBall => After::Flies,
        Kind::Dynamite => {
            shot.vel = shot.vel.map(|axis| axis * unit(rng));
            shot.air_ticks = 0;
            After::Flies
        }
        _ if !taken => {
            shot.bounce_back();
            After::Flies
        }
        Kind::Flail => After::PulledBack,
        Kind::Spear | Kind::Knife => {
            let cost = if shot.kind == Kind::Knife { 2 } else { 1 };
            match wear {
                Some((worn, max)) if worn + cost <= max => {
                    shot.vel = [0.0; 3].map(|_: f64| 0.2 * unit(rng) - 0.1);
                    After::Worn(worn + cost)
                }
                _ => After::Gone,
            }
        }
        Kind::Pellet | Kind::Bolt | Kind::Dart | Kind::Javelin => After::Gone,
    }
}

pub fn hit_sound(kind: Kind, rng: &mut XorShift64) -> Option<Sound> {
    let r = unit(rng);
    let (event, pitch) = match kind {
        Kind::Bolt => ("minecraft:entity.arrow.hit", 1.2 / (r * 0.2 + 0.4)),
        Kind::Dart => ("minecraft:entity.arrow.hit", 1.2 / (r * 0.2 + 0.2)),
        Kind::Spear | Kind::Javelin => ("minecraft:entity.arrow.hit", 1.0 / (r * 0.4 + 0.9)),
        Kind::Flail => ("minecraft:entity.player.hurt", r * 0.4 + 0.8),
        Kind::CannonBall => ("minecraft:entity.player.hurt", 1.2 / (r * 0.4 + 0.7)),
        Kind::Dynamite => return Some(fizz(rng)),
        Kind::Bullet | Kind::Pellet | Kind::Knife => return None,
    };
    Some(Sound {
        event,
        volume: 1.0,
        pitch,
    })
}
