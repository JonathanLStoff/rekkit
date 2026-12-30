mod console;
mod platform;
pub(super) mod railgun;
mod screens;
mod turret;

use rustbm::sentry::turret::NBT_HEALTH;
use mod_api::{Compound, Registrar, Tag};

pub fn register(r: &mut dyn Registrar) {
    platform::register(r);
    screens::register(r);
    turret::register(r);
    railgun::register(r);
}

fn saved_health(nbt: &Compound) -> Option<i32> {
    match nbt.get(&NBT_HEALTH.into())? {
        Tag::Byte(value) => Some(i32::from(*value)),
        Tag::Short(value) => Some(i32::from(*value)),
        Tag::Int(value) => Some(*value),
        Tag::Float(bits) => Some(f32::from_bits(*bits) as i32),
        Tag::Double(bits) => Some(f64::from_bits(*bits) as i32),
        _ => None,
    }
}
