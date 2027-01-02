pub const WAIT: u32 = 80;
pub const EMERGENCY: i32 = 8;
pub const COOLDOWN: u32 = 1200;
pub const KINETIC_COOLDOWN: u32 = 400;
pub const HEAL_COOLDOWN: u32 = 400;
pub const HEAL_TICKS: i32 = 240;
pub const INTERVAL: i32 = 40;
pub const CHARGED_STEP: i32 = 10;
pub const POINT_COST: i32 = 50;

pub fn base(item: &str) -> i32 {
    match item {
        "ring_of_protection" => 1,
        "ring_of_runic_shielding" => 5,
        "charged_ring_of_shielding" | "revitalizing_ring_of_shielding" => 4,
        "amulet_of_runic_shielding" => 8,
        "amulet_of_emergency_shielding" => 7,
        "girdle_of_runic_shielding" => 10,
        "kinetic_girdle_of_shielding" => 9,
        _ => 0,
    }
}

pub fn interval(charged: i32) -> u32 {
    (INTERVAL - CHARGED_STEP * charged).max(0) as u32
}

pub fn blast(kinetic: i32) -> f32 {
    1.5 + 0.5 * kinetic as f32
}

pub fn absorb(charge: i32, damage: f32) -> (f32, i32) {
    let held = charge.max(0);
    if damage <= held as f32 {
        (0.0, held - damage.ceil() as i32)
    } else {
        (damage - held as f32, 0)
    }
}
