pub mod items;
pub mod liquids;
pub mod pipes;
pub mod screens;
pub mod teleport;
pub mod tether;

use mod_api::{Compound, Tag};

pub fn dice(now: i64, pos: [i32; 3]) -> rekkit_core::util::XorShift64 {
    let [x, y, z] = pos.map(|c| u64::from(c as u32));
    let seed = (now as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ x << 42 ^ y << 21 ^ z;
    rekkit_core::util::XorShift64::new(seed)
}

pub fn draw<T>(all: &mut Vec<T>, dice: &mut rekkit_core::util::XorShift64) -> Option<T> {
    let at = dice.next_u64() % all.len().max(1) as u64;
    (!all.is_empty()).then(|| all.swap_remove(at as usize))
}

pub fn int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        _ => 0,
    }
}

pub fn on(nbt: &Compound, key: &str) -> bool {
    int(nbt, key) != 0
}
