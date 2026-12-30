use mod_api::*;
use std::sync::Arc;

const ELEMENTAL_TEXTURE: [f32; 2] = [64.0, 32.0];

const GRUNT_TEXTURE: [f32; 2] = [128.0, 64.0];

const SPIN: f32 = 0.1;
const FOUR: f32 = std::f32::consts::FRAC_PI_4;

#[derive(Clone, Copy)]
pub enum Move {
    Still,

    Spin(usize),

    Head,

    Swing(f32, f32),

    Stride(f32),
}

pub struct Part {
    pub pivot: [f32; 3],
    pub origin: [f32; 3],
    pub size: [f32; 3],
    pub tex: [f32; 2],
    pub mirror: bool,
    pub rest: [f32; 3],
    pub motion: Move,
}

const fn core(s: f32, tex: [f32; 2], rest: [f32; 3], motion: Move) -> Part {
    Part {
        pivot: [0.0, 14.0, 0.0],
        origin: [-s / 2.0; 3],
        size: [s; 3],
        tex,
        mirror: false,
        rest,
        motion,
    }
}

pub const ELEMENTAL: &[Part] = &[
    core(6.0, [33.0, 0.0], [0.0; 3], Move::Still),
    core(8.0, [0.0, 0.0], [FOUR, FOUR, 0.0], Move::Spin(2)),
    core(8.0, [0.0, 0.0], [0.0, FOUR, FOUR], Move::Spin(0)),
    core(8.0, [0.0, 0.0], [FOUR, 0.0, FOUR], Move::Spin(1)),
];

const fn limb(
    pivot: [f32; 3],
    origin: [f32; 3],
    size: [f32; 3],
    tex: [f32; 2],
    mirror: bool,
    motion: Move,
) -> Part {
    Part {
        pivot,
        origin,
        size,
        tex,
        mirror,
        rest: [0.0; 3],
        motion,
    }
}

const PI: f32 = std::f32::consts::PI;

const GRUNT: &[Part] = &[
    limb(
        [0.0; 3],
        [-4.0, -8.0, -4.0],
        [8.0; 3],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0; 3],
        [-5.0, 0.0, -3.5],
        [10.0, 7.0, 7.0],
        [16.0, 16.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0; 3],
        [-4.0, 7.0, -2.0],
        [8.0, 5.0, 4.0],
        [16.0, 33.0],
        false,
        Move::Still,
    ),
    limb(
        [-6.0, 2.0, 0.0],
        [-3.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [50.0, 16.0],
        true,
        Move::Swing(PI, 1.0),
    ),
    limb(
        [6.0, 2.0, 0.0],
        [-1.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [50.0, 16.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-2.0, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 16.0],
        true,
        Move::Swing(PI, 1.0),
    ),
    limb(
        [2.0, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 16.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [0.0; 3],
        [-2.0, 7.0, -3.0],
        [4.0, 3.0, 1.0],
        [16.0, 43.0],
        false,
        Move::Still,
    ),
];

const fn bar(origin_x: f32, turn: f32) -> Part {
    Part {
        pivot: [0.0; 3],
        origin: [origin_x, 3.0, 4.0],
        size: [14.0, 1.0, 1.0],
        tex: [67.0, 20.0],
        mirror: false,
        rest: [0.0, 0.0, turn],
        motion: Move::Still,
    }
}

const ARMOUR: &[Part] = &[
    limb(
        [0.0; 3],
        [-4.5, -8.5, -4.5],
        [9.0; 3],
        [67.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [6.0, 2.0, 0.0],
        [1.5, 6.0, -2.5],
        [2.0, 6.0, 5.0],
        [67.0, 23.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-6.0, 2.0, 0.0],
        [-3.5, 6.0, -2.5],
        [2.0, 6.0, 5.0],
        [67.0, 23.0],
        true,
        Move::Swing(PI, 1.0),
    ),
    limb(
        [6.0, 2.0, 0.0],
        [-1.0, -2.5, -2.5],
        [5.0, 4.0, 5.0],
        [67.0, 35.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-6.0, 2.0, 0.0],
        [-4.0, -2.5, -2.5],
        [5.0, 4.0, 5.0],
        [67.0, 35.0],
        true,
        Move::Swing(PI, 1.0),
    ),
    bar(-3.0, FOUR),
    bar(-11.0, -FOUR),
];

const fn turned(part: Part, rest: [f32; 3]) -> Part {
    Part { rest, ..part }
}

const FALLEN_ANGEL: &[Part] = &[
    turned(
        limb(
            [0.0, 1.0, 2.0],
            [0.0, 0.0, 0.0],
            [10.0, 7.0, 0.0],
            [33.0, 8.0],
            true,
            Move::Still,
        ),
        [0.0, -0.9862, 0.0],
    ),
    turned(
        limb(
            [0.0, 1.0, 2.0],
            [-10.0, 0.0, 0.0],
            [10.0, 7.0, 0.0],
            [33.0, 8.0],
            false,
            Move::Still,
        ),
        [0.0, 0.9862, 0.0],
    ),
    limb(
        [0.0, 0.0, 0.0],
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, 0.0, 0.0],
        [-4.0, 0.0, -2.0],
        [8.0, 12.0, 4.0],
        [16.0, 16.0],
        false,
        Move::Still,
    ),
    limb(
        [-5.0, 2.0, 0.0],
        [-3.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [40.0, 16.0],
        false,
        Move::Swing(PI, 1.4),
    ),
    limb(
        [5.0, 2.0, 0.0],
        [-1.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [40.0, 16.0],
        true,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-2.0, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 16.0],
        false,
        Move::Swing(PI, 1.4),
    ),
    limb(
        [2.0, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 16.0],
        true,
        Move::Swing(0.0, 1.4),
    ),
];

const LOWER_GUARDIAN: &[Part] = &[
    limb(
        [0.0, -3.0, 0.0],
        [-8.0, -7.0, -4.0],
        [16.0, 14.0, 8.0],
        [0.0, 0.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, 4.0, 0.0],
        [-4.0, 0.0, -3.0],
        [8.0, 4.0, 6.0],
        [0.0, 25.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, -10.0, 0.0],
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        [29.0, 25.0],
        false,
        Move::Head,
    ),
    limb(
        [8.0, -8.0, 0.0],
        [0.0, -2.0, -2.0],
        [4.0, 18.0, 4.0],
        [17.0, 42.0],
        false,
        Move::Stride(0.0),
    ),
    limb(
        [-8.0, -8.0, 0.0],
        [-4.0, -2.0, -2.0],
        [4.0, 18.0, 4.0],
        [17.0, 42.0],
        true,
        Move::Stride(PI),
    ),
    limb(
        [4.0, 6.0, 0.0],
        [0.0, -2.0, -2.0],
        [4.0, 17.0, 4.0],
        [0.0, 42.0],
        false,
        Move::Stride(0.0),
    ),
    limb(
        [4.0, 6.0, 0.0],
        [0.0, 15.0, -6.0],
        [4.0, 3.0, 8.0],
        [34.0, 42.0],
        false,
        Move::Stride(0.0),
    ),
    limb(
        [-4.0, 6.0, 0.0],
        [-4.0, -2.0, -2.0],
        [4.0, 17.0, 4.0],
        [0.0, 42.0],
        true,
        Move::Stride(PI),
    ),
    limb(
        [-4.0, 6.0, 0.0],
        [-4.0, 15.0, -6.0],
        [4.0, 3.0, 8.0],
        [34.0, 42.0],
        true,
        Move::Stride(PI),
    ),
    limb(
        [0.0, -10.0, 0.0],
        [4.0, -11.0, 0.0],
        [1.0, 6.0, 1.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, -10.0, 0.0],
        [4.0, -7.0, -1.0],
        [1.0, 1.0, 1.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, -10.0, 0.0],
        [4.0, -6.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, -10.0, 0.0],
        [-5.0, -11.0, 0.0],
        [1.0, 6.0, 1.0],
        [0.0, 0.0],
        true,
        Move::Head,
    ),
    limb(
        [0.0, -10.0, 0.0],
        [-5.0, -7.0, -1.0],
        [1.0, 1.0, 1.0],
        [0.0, 0.0],
        true,
        Move::Head,
    ),
    limb(
        [0.0, -10.0, 0.0],
        [-5.0, -6.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.0, 0.0],
        true,
        Move::Head,
    ),
];

const BILE_DEMON: &[Part] = &[
    limb(
        [0.0, 10.0, 0.0],
        [-8.0, -1.0, -10.0],
        [16.0, 15.0, 18.0],
        [0.0, 31.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, 10.0, 0.0],
        [-7.0, -4.0, -6.0],
        [14.0, 4.0, 14.0],
        [70.0, 46.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, 6.0, 3.0],
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, 6.0, 3.0],
        [-1.0, -4.0, -5.0],
        [2.0, 1.0, 1.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, 6.0, 3.0],
        [4.0, -7.0, 0.0],
        [16.0, 1.0, 1.0],
        [93.0, 1.0],
        false,
        Move::Head,
    ),
    limb(
        [7.0, 8.0, 3.0],
        [0.0, -2.0, -2.0],
        [1.0, 4.0, 4.0],
        [80.0, 1.0],
        false,
        Move::Stride(0.0),
    ),
    limb(
        [7.0, 8.0, 3.0],
        [1.0, -2.0, -2.0],
        [4.0, 18.0, 4.0],
        [62.0, 1.0],
        false,
        Move::Stride(0.0),
    ),
    limb(
        [0.0, 6.0, 3.0],
        [17.0, -6.0, 0.0],
        [1.0, 6.0, 1.0],
        [95.0, 5.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, 6.0, 3.0],
        [15.0, 0.0, -2.0],
        [5.0, 5.0, 5.0],
        [107.0, 4.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, 6.0, 3.0],
        [-20.0, -7.0, 0.0],
        [16.0, 1.0, 1.0],
        [93.0, 1.0],
        true,
        Move::Head,
    ),
    limb(
        [0.0, 6.0, 3.0],
        [-18.0, -6.0, 0.0],
        [1.0, 6.0, 1.0],
        [95.0, 5.0],
        true,
        Move::Head,
    ),
    limb(
        [0.0, 6.0, 3.0],
        [-20.0, 0.0, -2.0],
        [5.0, 5.0, 5.0],
        [107.0, 4.0],
        true,
        Move::Head,
    ),
    limb(
        [-7.0, 8.0, 3.0],
        [-1.0, -2.0, -2.0],
        [1.0, 4.0, 4.0],
        [80.0, 1.0],
        true,
        Move::Stride(PI),
    ),
    limb(
        [-7.0, 8.0, 3.0],
        [-5.0, -2.0, -2.0],
        [4.0, 18.0, 4.0],
        [62.0, 1.0],
        true,
        Move::Stride(PI),
    ),
];

const WINGED_FIRE_DEMON: &[Part] = &[
    limb(
        [2.0, 5.0, 0.0],
        [0.0, -3.0, -3.0],
        [6.0, 6.0, 6.0],
        [40.0, 36.0],
        false,
        Move::Still,
    ),
    limb(
        [2.0, 5.0, 0.0],
        [1.0, 3.0, -2.0],
        [4.0, 16.0, 4.0],
        [48.0, 16.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [0.0, 1.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 6.0, 4.0],
        [48.0, 0.0],
        false,
        Move::Still,
    ),
    limb(
        [-2.0, 5.0, 0.0],
        [-6.0, -3.0, -3.0],
        [6.0, 6.0, 6.0],
        [40.0, 36.0],
        true,
        Move::Still,
    ),
    limb(
        [-2.0, 5.0, 0.0],
        [-5.0, 3.0, -2.0],
        [4.0, 16.0, 4.0],
        [48.0, 16.0],
        true,
        Move::Swing(PI, 1.0),
    ),
    limb(
        [0.0, 1.0, 0.0],
        [-5.0, -14.0, -3.0],
        [10.0, 14.0, 6.0],
        [0.0, 44.0],
        false,
        Move::Still,
    ),
    limb(
        [5.0, -10.0, 0.0],
        [0.0, -5.0, -4.0],
        [8.0, 7.0, 8.0],
        [0.0, 29.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [5.0, -10.0, 0.0],
        [3.0, 2.0, -2.0],
        [4.0, 12.0, 4.0],
        [32.0, 0.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [0.0, -14.0, -1.0],
        [-4.0, -7.0, -4.0],
        [8.0, 8.0, 8.0],
        [32.0, 48.0],
        false,
        Move::Head,
    ),
    limb(
        [-5.0, -10.0, 0.0],
        [-8.0, -5.0, -4.0],
        [8.0, 7.0, 8.0],
        [0.0, 29.0],
        true,
        Move::Swing(PI, 1.0),
    ),
    limb(
        [-5.0, -10.0, 0.0],
        [-7.0, 2.0, -2.0],
        [4.0, 12.0, 4.0],
        [32.0, 0.0],
        true,
        Move::Swing(PI, 1.0),
    ),
    limb(
        [0.0, -11.0, 3.0],
        [0.0, -2.0, 0.0],
        [16.0, 12.0, 0.0],
        [0.0, 0.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, -11.0, 3.0],
        [-16.0, -2.0, 0.0],
        [16.0, 12.0, 0.0],
        [0.0, 0.0],
        true,
        Move::Still,
    ),
    limb(
        [0.0, -14.0, -1.0],
        [4.0, -9.0, -1.0],
        [1.0, 5.0, 1.0],
        [0.0, 12.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, -14.0, -1.0],
        [-5.0, -9.0, -1.0],
        [1.0, 5.0, 1.0],
        [0.0, 12.0],
        true,
        Move::Head,
    ),
    limb(
        [0.0, -14.0, -1.0],
        [4.0, -10.0, 0.0],
        [1.0, 5.0, 1.0],
        [4.0, 12.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, -14.0, -1.0],
        [-5.0, -10.0, 0.0],
        [1.0, 5.0, 1.0],
        [4.0, 12.0],
        true,
        Move::Head,
    ),
];

const SHADE: &[Part] = &[
    limb(
        [0.0, -4.0, 0.0],
        [-6.0, 0.0, -3.0],
        [12.0, 12.0, 6.0],
        [0.0, 45.0],
        false,
        Move::Still,
    ),
    turned(
        limb(
            [0.0, 8.0, 0.0],
            [-2.0, 1.0, -2.0],
            [4.0, 6.0, 4.0],
            [37.0, 43.0],
            false,
            Move::Still,
        ),
        [0.122173, 0.0, 0.0],
    ),
    turned(
        limb(
            [0.0, 8.0, 0.0],
            [-1.5, 6.0, -3.0],
            [3.0, 6.0, 3.0],
            [37.0, 54.0],
            false,
            Move::Still,
        ),
        [0.4363323, 0.0, 0.0],
    ),
    limb(
        [6.0, -2.0, 0.0],
        [0.0, -4.0, -2.0],
        [4.0, 20.0, 4.0],
        [0.0, 0.0],
        false,
        Move::Still,
    ),
    limb(
        [-6.0, -2.0, 0.0],
        [-4.0, -4.0, -2.0],
        [4.0, 20.0, 4.0],
        [0.0, 0.0],
        true,
        Move::Still,
    ),
    limb(
        [0.0, -4.0, -1.0],
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        [17.0, 0.0],
        false,
        Move::Head,
    ),
];

const ICE_DEMON: &[Part] = &[
    limb(
        [0.0, -3.0, 0.0],
        [-3.0, -8.0, -3.0],
        [6.0, 8.0, 6.0],
        [40.0, 0.0],
        false,
        Move::Head,
    ),
    turned(
        limb(
            [0.0, -3.0, 0.0],
            [3.0, -7.0, 2.0],
            [1.0, 1.0, 10.0],
            [0.0, 0.0],
            false,
            Move::Head,
        ),
        [0.4363323, 0.0, 0.0],
    ),
    turned(
        limb(
            [0.0, -3.0, 0.0],
            [-4.0, -7.0, 2.0],
            [1.0, 1.0, 10.0],
            [0.0, 0.0],
            true,
            Move::Head,
        ),
        [0.4363323, 0.0, 0.0],
    ),
    limb(
        [0.0, -3.0, 0.0],
        [-4.0, 0.0, -2.0],
        [8.0, 13.0, 4.0],
        [40.0, 15.0],
        false,
        Move::Still,
    ),
    limb(
        [4.0, -1.0, 0.0],
        [0.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 48.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-4.0, -1.0, 0.0],
        [-4.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 48.0],
        true,
        Move::Swing(PI, 1.4),
    ),
    limb(
        [4.0, -1.0, 0.0],
        [0.0, 6.0, -2.5],
        [5.0, 2.0, 5.0],
        [32.0, 57.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-4.0, -1.0, 0.0],
        [-5.0, 6.0, -2.5],
        [5.0, 2.0, 5.0],
        [32.0, 57.0],
        true,
        Move::Swing(PI, 1.4),
    ),
    turned(
        limb(
            [4.0, -1.0, 0.0],
            [4.9, 0.0, -0.5],
            [1.0, 6.0, 1.0],
            [0.0, 0.0],
            false,
            Move::Swing(0.0, 1.4),
        ),
        [0.0, 0.0, 0.1396263],
    ),
    turned(
        limb(
            [4.0, -1.0, 0.0],
            [5.0, 0.0, 0.0],
            [1.0, 6.0, 1.0],
            [0.0, 0.0],
            false,
            Move::Swing(0.0, 1.4),
        ),
        [0.0, 0.5585054, 0.1919862],
    ),
    turned(
        limb(
            [4.0, -1.0, 0.0],
            [5.0, 0.0, -1.0],
            [1.0, 6.0, 1.0],
            [0.0, 0.0],
            false,
            Move::Swing(0.0, 1.4),
        ),
        [0.0, -0.5585054, 0.1919862],
    ),
    turned(
        limb(
            [-4.0, -1.0, 0.0],
            [-5.9, 0.0, -0.5],
            [1.0, 6.0, 1.0],
            [0.0, 0.0],
            false,
            Move::Swing(PI, 1.4),
        ),
        [0.0, 0.0, -0.1396263],
    ),
    turned(
        limb(
            [-4.0, -1.0, 0.0],
            [-6.0, 0.0, 0.0],
            [1.0, 6.0, 1.0],
            [0.0, 0.0],
            false,
            Move::Swing(PI, 1.4),
        ),
        [0.0, -0.5585054, -0.1919862],
    ),
    turned(
        limb(
            [-4.0, -1.0, 0.0],
            [-6.0, 0.0, -1.0],
            [1.0, 6.0, 1.0],
            [0.0, 0.0],
            false,
            Move::Swing(PI, 1.4),
        ),
        [0.0, 0.5585054, -0.1919862],
    ),
    limb(
        [2.0, 10.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 14.0, 4.0],
        [16.0, 46.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-2.0, 10.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 14.0, 4.0],
        [16.0, 46.0],
        true,
        Move::Swing(PI, 1.4),
    ),
    turned(
        limb(
            [0.0, 8.0, 1.5],
            [-0.5, 0.0, -0.5],
            [1.0, 10.0, 1.0],
            [0.0, 12.0],
            false,
            Move::Still,
        ),
        [0.5948578, 0.0, 0.0],
    ),
];

const BOULDER_FIST: &[Part] = &[
    turned(
        limb(
            [0.0, 6.0, -6.0],
            [-5.0, -2.0, -3.0],
            [10.0, 18.0, 6.0],
            [0.0, 40.0],
            false,
            Move::Still,
        ),
        [1.22173, 0.0, 0.0],
    ),
    limb(
        [5.0, 6.0, -6.0],
        [0.0, -2.0, -2.0],
        [4.0, 14.0, 4.0],
        [48.0, 33.0],
        false,
        Move::Swing(0.0, 0.9),
    ),
    limb(
        [-5.0, 6.0, -6.0],
        [-4.0, -2.0, -2.0],
        [4.0, 14.0, 4.0],
        [48.0, 33.0],
        true,
        Move::Swing(PI, 0.9),
    ),
    limb(
        [5.0, 6.0, -6.0],
        [-1.0, 12.0, -3.0],
        [6.0, 6.0, 6.0],
        [33.0, 52.0],
        false,
        Move::Swing(0.0, 0.9),
    ),
    limb(
        [-5.0, 6.0, -6.0],
        [-5.0, 12.0, -3.0],
        [6.0, 6.0, 6.0],
        [33.0, 52.0],
        true,
        Move::Swing(PI, 0.9),
    ),
    turned(
        limb(
            [5.0, 11.0, 7.0],
            [0.0, -1.0, -1.0],
            [4.0, 6.0, 2.0],
            [0.0, 25.0],
            false,
            Move::Swing(0.0, 0.8),
        ),
        [-FOUR, 0.0, 0.0],
    ),
    turned(
        limb(
            [-5.0, 11.0, 7.0],
            [-4.0, -1.0, -1.0],
            [4.0, 6.0, 2.0],
            [0.0, 25.0],
            true,
            Move::Swing(PI, 0.8),
        ),
        [-FOUR, 0.0, 0.0],
    ),
    turned(
        limb(
            [5.0, 11.0, 7.0],
            [0.0, 5.0, -1.0],
            [4.0, 2.0, 12.0],
            [1.0, 25.0],
            false,
            Move::Swing(0.0, 0.8),
        ),
        [-FOUR, 0.0, 0.0],
    ),
    turned(
        limb(
            [-5.0, 11.0, 7.0],
            [-4.0, 5.0, -1.0],
            [4.0, 2.0, 12.0],
            [1.0, 25.0],
            true,
            Move::Swing(PI, 0.8),
        ),
        [-FOUR, 0.0, 0.0],
    ),
    limb(
        [5.0, 11.0, 7.0],
        [0.0, 11.0, -1.0],
        [4.0, 2.0, 5.0],
        [22.0, 25.0],
        false,
        Move::Swing(0.0, 0.8),
    ),
    limb(
        [-5.0, 11.0, 7.0],
        [-4.0, 11.0, -1.0],
        [4.0, 2.0, 5.0],
        [22.0, 25.0],
        true,
        Move::Swing(PI, 0.8),
    ),
    limb(
        [0.0, 5.0, -7.0],
        [-3.0, -5.0, -5.0],
        [6.0, 6.0, 6.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
];

const SMALL_EARTH_GOLEM: &[Part] = &[
    limb(
        [1.0, 19.0, 0.0],
        [-1.0, 0.0, -1.0],
        [2.0, 5.0, 2.0],
        [13.0, 0.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-1.0, 19.0, 0.0],
        [-1.0, 0.0, -1.0],
        [2.0, 5.0, 2.0],
        [13.0, 0.0],
        true,
        Move::Swing(PI, 1.4),
    ),
    limb(
        [0.0, 14.0, 0.0],
        [-2.0, 0.0, -1.0],
        [4.0, 5.0, 2.0],
        [0.0, 7.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, 14.0, 0.0],
        [-1.5, -3.0, -2.0],
        [3.0, 3.0, 3.0],
        [0.0, 0.0],
        false,
        Move::Head,
    ),
    limb(
        [0.0, 14.0, 0.0],
        [-1.0, 0.5, -2.0],
        [2.0, 3.0, 1.0],
        [22.0, 0.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, 14.0, 0.0],
        [1.0, 1.5, -2.0],
        [1.0, 1.0, 1.0],
        [22.0, 5.0],
        false,
        Move::Still,
    ),
    limb(
        [0.0, 14.0, 0.0],
        [-2.0, 1.5, -2.0],
        [1.0, 1.0, 1.0],
        [22.0, 5.0],
        true,
        Move::Still,
    ),
    limb(
        [2.0, 15.0, 0.0],
        [0.0, -1.0, -1.0],
        [2.0, 5.0, 2.0],
        [13.0, 7.0],
        false,
        Move::Swing(0.0, 1.4),
    ),
    limb(
        [-2.0, 15.0, 0.0],
        [-2.0, -1.0, -1.0],
        [2.0, 5.0, 2.0],
        [13.0, 7.0],
        true,
        Move::Swing(PI, 1.4),
    ),
    limb(
        [0.0, 14.0, 0.0],
        [-1.5, 1.5, 1.0],
        [3.0, 1.0, 1.0],
        [22.0, 8.0],
        false,
        Move::Still,
    ),
];

const SUMMONED: [(&str, [f32; 2], &[Part]); 8] = [
    ("fallen_angel", [64.0, 32.0], FALLEN_ANGEL),
    ("lower_guardian", [64.0, 64.0], LOWER_GUARDIAN),
    ("bile_demon", [128.0, 64.0], BILE_DEMON),
    ("winged_fire_demon", [64.0, 64.0], WINGED_FIRE_DEMON),
    ("small_earth_golem", [32.0, 32.0], SMALL_EARTH_GOLEM),
    ("ice_demon", [64.0, 64.0], ICE_DEMON),
    ("boulder_fist", [64.0, 64.0], BOULDER_FIST),
    ("shade", [64.0, 64.0], SHADE),
];

pub struct Body {
    sprite: String,
    texture: [f32; 2],
    parts: &'static [Part],

    extra: &'static [Part],

    scale: (f32, f32),
}

impl EntityRenderer for Body {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {

        if let Some(living) = &entity.living {
            draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
            if living.death_time > 0.0 {
                let fallen = (living.death_time - 1.0).max(0.0) / 20.0 * 1.6;
                let roll = -90.0 * fallen.sqrt().min(1.0);
                draw.rotate_about([0.0, 0.0, 1.0], roll, [0.0; 3]);
            }
        }
        let (size, lift) = self.scale;
        draw.translate([0.0, lift, 0.0]);
        draw.scale([size; 3]);
        self.draw_parts(entity, draw);
        Ok(())
    }
}

impl Body {

    fn draw_parts(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) {
        let red = entity.living.is_some_and(|living| living.has_red_overlay);
        let tint = if red { 0xFFB3B3 } else { 0xFFFFFF };
        for part in self.parts.iter().chain(self.extra) {
            let mut angles = part.rest;
            match (part.motion, &entity.living) {
                (Move::Spin(axis), _) => angles[axis] = entity.age * SPIN,
                (Move::Head, Some(living)) => {
                    angles[0] += living.x_rot.to_radians();
                    angles[1] = living.y_rot.to_radians();
                }
                (Move::Swing(phase, reach), Some(living)) => {
                    angles[0] += (living.walk_animation_pos * 0.6662 + phase).cos()
                        * reach
                        * living.walk_animation_speed;
                }
                (Move::Stride(phase), Some(living)) => {
                    angles[0] = (living.walk_animation_pos * 0.3662 + phase).cos()
                        * living.walk_animation_speed;
                }
                _ => {}
            }
            let [x, y, z] = part.pivot;
            let [ox, oy, oz] = part.origin;
            let [w, h, d] = part.size;
            draw.push();
            draw.translate([-x / 16.0, 1.5 - y / 16.0, z / 16.0]);
            draw.rotate_about([0.0, 0.0, 1.0], angles[2].to_degrees(), [0.0; 3]);
            draw.rotate_about([0.0, 1.0, 0.0], -angles[1].to_degrees(), [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], -angles[0].to_degrees(), [0.0; 3]);
            let _ = draw.cube(
                [-(ox + w), -(oy + h), oz],
                [-ox, -oy, oz + d],
                faces(&self.sprite, self.texture, part),
                tint,
            );
            draw.pop();
        }
    }
}

fn faces<'a>(sprite: &'a str, texture: [f32; 2], part: &Part) -> [Option<CubeFace<'a>>; 6] {
    let [x, y] = part.tex;
    let [w, h, d] = part.size;
    let uv = |u0: f32, v0: f32, u: f32, v: f32| {
        let (a, b) = if part.mirror {
            (u0 + u, u0)
        } else {
            (u0, u0 + u)
        };
        Some(CubeFace::new(sprite).with_uv([
            a * 16.0 / texture[0],
            v0 * 16.0 / texture[1],
            b * 16.0 / texture[0],
            (v0 + v) * 16.0 / texture[1],
        ]))
    };
    let mut sides = [uv(x, y + d, d, h), uv(x + d + w, y + d, d, h)];
    if part.mirror {
        sides.reverse();
    }
    let [west, east] = sides;
    [
        uv(x + d + w, y, w, d),
        uv(x + d, y, w, d),
        uv(x + d, y + d, w, h),
        uv(x + 2.0 * d + w, y + d, w, h),
        west,
        east,
    ]
}

const ELEMENTALS: [(&str, &str); 6] = [
    (
        "blood_magic:air_elemental",
        "blood_magic:entity/air_elemental",
    ),
    (
        "blood_magic:water_elemental",
        "blood_magic:entity/water_elemental",
    ),
    (
        "blood_magic:earth_elemental",
        "blood_magic:entity/earth_elemental",
    ),
    (
        "blood_magic:fire_elemental",
        "blood_magic:entity/fire_elemental",
    ),
    (
        "blood_magic:shade_elemental",
        "blood_magic:entity/shade_elemental",
    ),
    (
        "blood_magic:holy_elemental",
        "blood_magic:entity/holy_elemental",
    ),
];

const GRUNTS: [(&str, &str); 5] = [
    (
        "blood_magic:minor_demon_grunt",
        "blood_magic:entity/minor_demon_grunt",
    ),
    (
        "blood_magic:minor_demon_grunt_fire",
        "blood_magic:entity/minor_demon_grunt_fire",
    ),
    (
        "blood_magic:minor_demon_grunt_ice",
        "blood_magic:entity/minor_demon_grunt_ice",
    ),
    (
        "blood_magic:minor_demon_grunt_earth",
        "blood_magic:entity/minor_demon_grunt_earth",
    ),
    (
        "blood_magic:minor_demon_grunt_wind",
        "blood_magic:entity/minor_demon_grunt_wind",
    ),
];

const GUARDIANS: [(&str, &str); 5] = [
    (
        "blood_magic:minor_demon_grunt_guardian",
        "blood_magic:entity/minor_demon_grunt_guardian",
    ),
    (
        "blood_magic:minor_demon_grunt_guardian_fire",
        "blood_magic:entity/minor_demon_grunt_guardian_fire",
    ),
    (
        "blood_magic:minor_demon_grunt_guardian_ice",
        "blood_magic:entity/minor_demon_grunt_guardian_ice",
    ),
    (
        "blood_magic:minor_demon_grunt_guardian_earth",
        "blood_magic:entity/minor_demon_grunt_guardian_earth",
    ),
    (
        "blood_magic:minor_demon_grunt_guardian_wind",
        "blood_magic:entity/minor_demon_grunt_guardian_wind",
    ),
];

pub fn register(event: &mut RegisterEntityRenderersEvent<'_>) {
    let none: &[Part] = &[];
    let elementals = ELEMENTALS.map(|row| (row, ELEMENTAL_TEXTURE, ELEMENTAL, none));
    let grunts = GRUNTS.map(|row| (row, GRUNT_TEXTURE, GRUNT, none));
    let guardians = GUARDIANS.map(|row| (row, GRUNT_TEXTURE, GRUNT, ARMOUR));
    let all = elementals.into_iter().chain(grunts).chain(guardians);
    for ((kind, sprite), texture, parts, extra) in all {
        event.renderers.register(
            kind.into(),
            Arc::new(Body {
                sprite: sprite.into(),
                texture,
                parts,
                extra,
                scale: (1.0, 0.0),
            }),
        );
    }
    for (name, texture, parts) in SUMMONED {
        event.renderers.register(
            format!("blood_magic:{name}"),
            Arc::new(Body {
                sprite: format!("blood_magic:entity/{name}"),
                texture,
                parts,
                extra: none,

                scale: if name == "bile_demon" {
                    (1.3, 0.0375)
                } else {
                    (1.0, 0.0)
                },
            }),
        );
    }
}
