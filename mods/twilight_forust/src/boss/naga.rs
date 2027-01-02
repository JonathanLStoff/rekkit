use super::{segment_count, within};

pub const HEAD: &str = "naga";
pub const SEGMENT: &str = "naga_segment";
pub const MAX_SEGMENTS: u32 = 12;
pub const TRAIL_STEP: usize = 2;
pub const LEASH: [f64; 3] = [23.0, 3.5, 23.0];
pub const SPAWN_CHECK: [f64; 3] = [50.0, 10.0, 50.0];
pub const SPAWN_RANGE: f64 = 50.0;
pub const TARGET_RANGE: f64 = 80.0;
pub const ATTACK_COOLDOWN: u32 = 20;
pub const REGEN_QUIET: u32 = 600;
pub const REGEN_PERIOD: u32 = 20;
pub const BASE_SPEED: f64 = 0.6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

pub fn max_health(difficulty: Difficulty) -> f32 {
    match difficulty {
        Difficulty::Easy => 120.0,
        Difficulty::Normal => 200.0,
        Difficulty::Hard => 250.0,
    }
}

pub fn segment_health(max: f32) -> f32 {
    max / 10.0
}

pub fn segments_for(health: f32, max: f32) -> u32 {
    segment_count(health, segment_health(max), MAX_SEGMENTS)
}

pub fn body_speed(segments: u32) -> f64 {
    BASE_SPEED - f64::from(segments) / f64::from(MAX_SEGMENTS) * 0.2
}

pub fn drop_count(roll: u32) -> u32 {
    6 + roll % 6
}

pub fn spawn_delay(roll: u32) -> u32 {
    200 + roll % 600
}

pub fn in_leash(home: [f64; 3], at: [f64; 3]) -> bool {
    within(home, at, LEASH)
}
