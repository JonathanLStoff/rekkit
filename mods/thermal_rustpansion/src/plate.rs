//! The plates' rules: directions, vectors, the impulse push and the teleport price.

use std::f64::consts::PI;
use std::ops::Neg;

/// Directions in the plate's own frame, 0 to 5 (also the engine's facing names, in `Side::ALL` order).
pub const AIMS: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
/// The powered plates' direction: always away from the plate, never turned.
pub const POWERED: u8 = 7;

/// The side the plate lies on (0 = floor) for a `facing`: the opposite of the clicked face.
pub fn alignment(facing: &str) -> u8 {
    let i = AIMS.iter().position(|&a| a == facing).unwrap_or(1);
    (i ^ 1) as u8
}

/// A vector of the floor frame turned to lie on side `alignment`.
pub fn fix<T: Copy + Neg<Output = T>>(alignment: u8, [x, y, z]: [T; 3]) -> [T; 3] {
    match alignment {
        1 => [x, -y, z],
        2 => [x, z, y],
        3 => [x, z, -y],
        4 => [y, x, z],
        5 => [-y, x, z],
        _ => [x, y, z],
    }
}

/// `getVector(d)`: `d` blocks in `direction`.
pub fn vector(alignment: u8, direction: u8, d: i32) -> [i32; 3] {
    let d = if direction.is_multiple_of(2) { -d } else { d };
    fix(
        alignment,
        match direction >> 1 {
            1 => [0, 0, d],
            2 => [d, 0, 0],
            _ => [0, d, 0],
        },
    )
}

/// `getVector(f, u, s)`: forward, up and sideways of `direction`.
pub fn vector3(alignment: u8, direction: u8, f: f64, u: f64, s: f64) -> [f64; 3] {
    fix(
        alignment,
        match direction {
            0 => [0.0, -f, 0.0],
            1 => [0.0, f, 0.0],
            2 => [-s, u, -f],
            3 => [s, u, f],
            4 => [-f, u, -s],
            _ => [f, u, s],
        },
    )
}

/// The direction a plate is placed with, from the click's offset from the face centre.
pub fn click_direction(alignment: u8, [x, y, z]: [f64; 3]) -> u8 {
    let (a, b) = match alignment {
        0 | 1 => (x, z),
        2 | 3 => (x, y),
        _ => (y, z),
    };
    if a * a + b * b < 0.16 * 0.16 {
        return 1;
    }
    let i = (((a.atan2(b) + PI) * 4.0 / PI) as i32 + 1) & 7;
    [2, 4, 3, 5][(i >> 1) as usize]
}

/// The impulse plate's push. `intensity` 0 to 35, `angle` in tenths of a degree.
pub fn impulse_push(alignment: u8, direction: u8, intensity: i32, angle: i32) -> [f64; 3] {
    let rad = if direction < 2 {
        0.0
    } else {
        f64::from(angle) * PI / 1800.0
    };
    let speed = f64::from(intensity) / 10.0;
    vector3(
        alignment,
        direction,
        rad.cos() * speed,
        rad.sin() * speed,
        0.0,
    )
}

/// An entity's speed after the push: a speed against the push is dropped first.
pub fn pushed(speed: [f64; 3], push: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| {
        if push[i] == 0.0 {
            speed[i]
        } else if speed[i] * push[i] < 0.0 {
            push[i]
        } else {
            speed[i] + push[i]
        }
    })
}

/// The RF one teleport takes.
pub fn teleport_price(enderman: bool, dropped_item: bool, other_dimension: bool) -> u64 {
    let base: u64 = if other_dimension { 1_000_000 } else { 100_000 };
    if enderman {
        base * 2
    } else if dropped_item {
        base / 1000
    } else {
        base
    }
}
