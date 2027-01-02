pub mod cannon;
pub mod dispense;
pub mod draw;
pub mod dummy;
pub mod flight;
pub mod hits;
pub mod reload;
pub mod settings;
pub mod tether;
pub mod weapons;

use rekkit_core::util::XorShift64;

pub const MOD_ID: &str = "ferris_weaponry";

pub fn own_name(id: &str) -> Option<&str> {
    id.strip_prefix(MOD_ID)?.strip_prefix(':')
}

pub type V3 = [f64; 3];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sound {
    pub event: &'static str,
    pub volume: f64,
    pub pitch: f64,
}

impl Sound {
    pub(crate) fn new(event: &'static str, volume: f64, pitch: f64) -> Self {
        Self {
            event,
            volume,
            pitch,
        }
    }
}

pub(crate) const BOW: &str = "minecraft:entity.arrow.shoot";
pub(crate) const CLICK: &str = "minecraft:block.lever.click";
pub(crate) const EXPLODE: &str = "minecraft:entity.generic.explode";
pub(crate) const FUSE: &str = "minecraft:entity.tnt.primed";
pub(crate) const THUNDER: &str = "minecraft:entity.lightning_bolt.thunder";

pub(crate) fn unit(rng: &mut XorShift64) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

pub fn length(v: V3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn add_scaled(a: V3, b: V3, factor: f64) -> V3 {
    [
        a[0] + b[0] * factor,
        a[1] + b[1] * factor,
        a[2] + b[2] * factor,
    ]
}

pub fn look(yaw: f64, pitch: f64) -> V3 {
    let (yaw, pitch) = (yaw.to_radians(), pitch.to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}
