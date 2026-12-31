pub const BLUE: &str = "blue_slime";
pub const KING: &str = "king_blue_slime";
pub const FOOD: &str = "tconstruct:strange_food";
pub const SPAWN_WEIGHT: u32 = 1;
pub const BIOMES: &[&str] = &[
    "minecraft:forest",
    "minecraft:plains",
    "minecraft:windswept_hills",
    "minecraft:swamp",
    "minecraft:jungle",
    "minecraft:desert",
];
pub const KING_SIZE: u8 = 8;
pub const KING_HEALTH: f64 = 100.0;
pub const KING_EXPERIENCE: u32 = 500;

pub fn spawn_size(rng: &mut dyn FnMut(u32) -> u32) -> u8 {
    match rng(299) {
        0..=148 => 2,
        149..=297 => 4,
        _ => 8,
    }
}

pub fn max_health(size: u8) -> f64 {
    if size <= 1 {
        return 4.0;
    }
    let s = u32::from(size);
    f64::from((s * s + 8).min(49))
}

pub fn contact_damage(size: u8) -> u32 {
    if size >= 2 {
        u32::from(size)
    } else {
        0
    }
}

pub fn touches(size: u8, distance_sq: f64) -> bool {
    let reach = 0.6 * f64::from(size);
    size >= 2 && distance_sq < reach * reach
}

pub fn jump_height(size: u8) -> f64 {
    0.05 * f64::from(size) + 0.37
}

pub fn jump_delay(near_player: bool, rng: &mut dyn FnMut(u32) -> u32) -> u32 {
    let delay = 40 + rng(120);
    if near_player {
        (delay / 12).max(1)
    } else {
        delay
    }
}

pub fn shrink(size: u8, bright: bool, rng: &mut dyn FnMut(u32) -> u32) -> u8 {
    if bright && rng(5) == 0 {
        size.saturating_sub(1)
    } else {
        size
    }
}

pub fn split_size(size: u8) -> Option<u8> {
    (2..8).contains(&size).then_some(size / 2)
}

pub fn food_drops(size: u8, looting: u32, rng: &mut dyn FnMut(u32) -> u32) -> u32 {
    if size < 8 && rng(2) != 0 {
        return 0;
    }
    rng(3) + rng(u32::from(size).max(1)) + rng(looting + 1)
}

pub fn experience(size: u8) -> u32 {
    (u32::from(size) + 2) ^ u32::from(size)
}

pub fn king_children(rng: &mut dyn FnMut(u32) -> u32) -> u32 {
    15 + rng(6)
}

pub fn burst_velocity(rng: &mut dyn FnMut(u32) -> u32) -> [f64; 3] {
    let x = f64::from(rng(1001)) / 1000.0 - 0.5;
    let z = f64::from(rng(1001)) / 1000.0 - 0.5;
    let y = -0.1 - f64::from(rng(20)) / 100.0;
    [x, y, z]
}
