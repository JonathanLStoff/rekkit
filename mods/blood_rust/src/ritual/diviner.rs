use super::{RuneKind, REGISTRY};

pub const MAX_META: u8 = 4;

pub const ENERGY: i32 = 100;

fn index(kind: RuneKind) -> u8 {
    match kind {
        RuneKind::Blank => 0,
        RuneKind::Water => 1,
        RuneKind::Fire => 2,
        RuneKind::Earth => 3,
        RuneKind::Air => 4,
        RuneKind::Dusk => 5,
        RuneKind::Dawn => 6,
    }
}

pub fn may_place(kind: RuneKind, displacement: u8) -> bool {
    index(kind) <= MAX_META + displacement
}

pub fn side_name(direction: u8) -> &'static str {
    match direction {
        0 | 1 => "NORTH",
        2 => "EAST",
        3 => "SOUTH",
        4 => "WEST",
        _ => "",
    }
}

pub fn next_direction(direction: u8) -> u8 {
    if direction < 4 {
        (direction + 1).max(1)
    } else {
        1
    }
}

pub fn rotate_ritual(current: &str, next: bool) -> &'static str {
    let len = REGISTRY.len();
    match REGISTRY.iter().position(|e| e.id == current) {
        Some(i) => {
            REGISTRY[if next {
                (i + 1) % len
            } else {
                (i + len - 1) % len
            }]
            .id
        }
        None if next => REGISTRY.first().map_or("", |e| e.id),
        None => REGISTRY.last().map_or("", |e| e.id),
    }
}
