use crate::flight::{fizz, Fuse, Kind};
use crate::{Sound, BOW, FUSE};
use rekkit_core::util::XorShift64;

pub const LEAST_DRAW: f64 = 0.1;

pub fn draw(held: u32) -> f64 {
    let seconds = f64::from(held) / 20.0;
    ((seconds * seconds + 2.0 * seconds) / 3.0).min(1.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JavelinThrow {
    pub draw: f64,
    pub critical: bool,
}

pub fn javelin(
    held: u32,
    airborne: bool,
    in_water: bool,
    pitch: f64,
    motion_y: f64,
) -> Option<JavelinThrow> {
    let plain = draw(held);
    if plain < LEAST_DRAW {
        return None;
    }
    let along = (pitch >= 0.0 && motion_y < 0.0) || (pitch <= 0.0 && motion_y > 0.0);
    let critical = airborne && !in_water && along;
    Some(JavelinThrow {
        draw: if critical { plain * 1.5 } else { plain },
        critical,
    })
}

pub fn throw_sound(kind: Kind, rng: &mut XorShift64) -> Option<Sound> {
    let r = rng.unit() * 0.4 + 0.8;
    match kind {
        Kind::Spear | Kind::Knife | Kind::Javelin => Some(Sound::new(BOW, 1.0, 1.0 / r)),
        Kind::Flail => Some(Sound::new(BOW, 0.5, 0.4 / r)),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DynamiteClick {
    Lit { fuse: u32, sound: Sound },
    Thrown(Fuse),
}

pub fn click_dynamite(lit: Option<u32>, rng: &mut XorShift64) -> DynamiteClick {
    match lit {
        Some(left) => DynamiteClick::Thrown(Fuse::of(left)),
        None => DynamiteClick::Lit {
            fuse: Fuse::lit(rng).ticks,
            sound: Sound::new(FUSE, 1.0, 1.0 / (rng.unit() * 0.4 + 0.8)),
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HeldFuse {
    Burns(u32),
    GoesOut(Sound),
}

pub fn burn_in_hand(left: u32, rng: &mut XorShift64) -> HeldFuse {
    match left.saturating_sub(1) {
        left if left > Fuse::GOES_OUT_IN_HAND_AT => HeldFuse::Burns(left),
        _ => HeldFuse::GoesOut(fizz(rng)),
    }
}
