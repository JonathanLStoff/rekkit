pub const CONVERSION: i32 = 100;

pub const ACTIVATION: f32 = 0.5;

pub const MAX_STORED: i32 = 10000;

pub const TICK_RATE: i64 = 20;

pub fn due(time: i64) -> bool {
    time % TICK_RATE == 0
}

pub fn fills(health: f32, max_health: f32, stored: i32) -> bool {
    max_health > 0.0 && health / max_health > ACTIVATION && stored < MAX_STORED
}

pub fn after_tick(stored: i32) -> i32 {
    (stored + CONVERSION).min(MAX_STORED)
}

pub fn pour(stored: i32, room: i32) -> (i32, i32) {
    let moved = stored.min(room).max(0);
    (moved, stored - moved)
}
