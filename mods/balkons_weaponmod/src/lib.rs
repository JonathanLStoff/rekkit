//! Balkon's Weapon Mod's rules without the engine: `hooks/` calls them on the world.

pub mod cannon;
pub mod dummy;
pub mod flight;
pub mod hits;
pub mod tether;

use rekkit_core::util::XorShift64;

pub const MOD_ID: &str = "balkons_weaponmod";

/// The name after `balkons_weaponmod:`; None for an item or entity that is not this mod's.
pub fn own_name(id: &str) -> Option<&str> {
    id.strip_prefix(MOD_ID)?.strip_prefix(':')
}

/// x, y, z in blocks, or blocks a tick.
pub type V3 = [f64; 3];

/// A vanilla sound event to play at the entity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sound {
    pub event: &'static str,
    pub volume: f64,
    pub pitch: f64,
}

/// A random number from 0 up to, not including, 1.
pub(crate) fn unit(rng: &mut XorShift64) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

pub(crate) fn length(v: V3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// `a + b * factor`
pub(crate) fn add_scaled(a: V3, b: V3, factor: f64) -> V3 {
    [
        a[0] + b[0] * factor,
        a[1] + b[1] * factor,
        a[2] + b[2] * factor,
    ]
}

/// The direction of a look in degrees: yaw 0 is south, pitch 90 is down.
pub fn look(yaw: f64, pitch: f64) -> V3 {
    let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}
