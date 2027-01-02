pub const DEPTH: i32 = 64;
pub const BASE_RADIUS: i32 = 2;
pub const DRAW: i32 = 100;
pub const CAP: i32 = 20;
pub const IDLE_PAUSE: i32 = 20;
pub const EMPTY_FACTOR: i32 = 4;
pub const DURABILITY: u32 = 1561;
pub const DEFAULT_SIDE: usize = 2;

pub fn radius(enlarge: u8) -> i32 {
    BASE_RADIUS + i32::from(enlarge)
}

pub fn width(enlarge: u8) -> i32 {
    1 + (i32::from(enlarge) + BASE_RADIUS) * 2
}

pub fn speed(potency: u8, efficiency: i32) -> i32 {
    i32::from(potency) + efficiency
}

fn work(speed: i32, hardness: f32) -> i32 {
    (10 - speed).max((hardness as i32) * 2 - speed * 2)
}

fn factor(empty: bool) -> i32 {
    if empty {
        EMPTY_FACTOR
    } else {
        1
    }
}

pub fn count(speed: i32, hardness: f32, empty: bool) -> i32 {
    work(speed, hardness) * factor(empty)
}

pub fn pause(speed: i32, hardness: f32, empty: bool) -> i32 {
    (10 + work(speed, hardness)) * factor(empty)
}

pub fn gain(drawn: i32, buffer: i32) -> i32 {
    (buffer + drawn / 5).min(CAP)
}

pub fn fortune(treasure: u8, pickaxe: i32) -> i32 {
    i32::from(treasure).max(pickaxe)
}
