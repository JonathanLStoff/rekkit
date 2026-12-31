//! The cannon's model (`ModelCannon`), its recoil, and the line its shot will take.

use std::f32::consts::{FRAC_PI_6, PI};

/// A box of the model, turned about `pivot`; pixels and radians, y down. The
/// original sets its `mirror` only after the box is made, which mirrors nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub offset: [f32; 2],
    pub pivot: [f32; 3],
    /// About x, before `flip`.
    pub turn: f32,
    /// About z.
    pub flip: f32,
}

/// How far the recoil has gone, by the ticks since the shot.
const KEYFRAMES: [f64; 13] = [
    0.0, 0.5, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1, 0.0,
];

const BODY: Part = Part {
    at: [-3.0, -5.0, -3.0],
    size: [6.0; 3],
    offset: [0.0, 0.0],
    pivot: [0.0, 11.0, 3.0],
    turn: 0.0,
    flip: 0.0,
};
const SHOOTER: Part = Part {
    at: [-2.0, -4.0, 2.0],
    size: [4.0, 4.0, 6.0],
    offset: [34.0, 0.0],
    ..BODY
};
const BASE: Part = Part {
    at: [-6.0, 0.0, -6.0],
    size: [12.0, 1.0, 12.0],
    offset: [14.0, 19.0],
    pivot: [0.0, 15.0, 0.0],
    ..BODY
};
/// Drawn three times on each side, each a twelfth of a turn on: that makes it round.
const WHEEL: Part = Part {
    at: [3.0, -3.0, -3.0],
    size: [1.0, 6.0, 6.0],
    offset: [0.0, 20.0],
    pivot: [0.0, 11.0, 0.0],
    ..BODY
};

/// The parts of a cannon that points up by `pitch` degrees and shot `since_fired` ticks ago.
pub fn parts(pitch: f64, since_fired: i32) -> [Part; 9] {
    let last = KEYFRAMES.len() - 1;
    let ease = KEYFRAMES[usize::try_from(since_fired).unwrap_or(0).min(last)];
    let pitch = pitch.to_radians();
    let back = 3.0 * ease;
    let rolled = 4.0 * ease as f32;
    let turn = (pitch + ease / 2.0) as f32;

    let body = Part {
        pivot: [0.0, 11.0, 3.0 - rolled],
        turn,
        ..BODY
    };
    let shooter = Part {
        pivot: [
            0.0,
            (11.0 + back * pitch.sin()) as f32,
            (3.0 - back * pitch.cos()) as f32 - rolled,
        ],
        turn,
        ..SHOOTER
    };
    let wheel = |third: u8, flip: f32| {
        let third = f32::from(third);
        let start = if flip == 0.0 { ease } else { -ease } as f32;
        Part {
            // Not quite in each other's place, or their sides would flicker.
            pivot: [-0.01 * third, 11.0, -rolled],
            turn: start + third * FRAC_PI_6,
            flip,
            ..WHEEL
        }
    };
    [
        body,
        shooter,
        BASE,
        wheel(0, 0.0),
        wheel(1, 0.0),
        wheel(2, 0.0),
        wheel(0, PI),
        wheel(1, PI),
        wheel(2, PI),
    ]
}

/// The points a shot with `motion` passes, from the middle of the cannon's block at `pos` on.
pub fn line(pos: [i32; 3], motion: [f64; 3]) -> Vec<[f64; 3]> {
    const POINTS: usize = 200;
    let mut at = pos.map(|v| f64::from(v) + 0.5);
    let mut speed = motion;
    (0..POINTS)
        .map(|_| {
            let point = at;
            speed = super::projectile::falls(speed);
            for (at, speed) in at.iter_mut().zip(speed) {
                *at += speed;
            }
            point
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stands_still_before_and_after_the_recoil() {
        let still = parts(45.0, 100);
        assert_eq!(parts(45.0, 0), still);
        assert_eq!(parts(45.0, 12), still);
        assert_eq!(parts(45.0, i32::MIN), still);
        assert_eq!(still[1].pivot, [0.0, 11.0, 3.0]);
        assert!((still[0].turn - PI / 4.0).abs() < 1.0e-6);
    }

    #[test]
    fn recoils_farthest_two_ticks_after_the_shot() {
        let [body, shooter, base, wheel, ..] = parts(0.0, 2);
        assert_eq!(body.pivot, [0.0, 11.0, -1.0]);
        assert_eq!(shooter.pivot, [0.0, 11.0, -4.0]);
        assert_eq!((body.turn, shooter.turn), (0.5, 0.5));
        assert_eq!(base, BASE);
        assert_eq!((wheel.pivot[2], wheel.turn), (-4.0, 1.0));
        assert_eq!(parts(0.0, 2)[6].turn, -1.0);
    }

    #[test]
    fn the_line_is_the_way_of_the_shot() {
        let line = line([0, 64, 0], [0.0, 1.0, 1.0]);
        assert_eq!(line.len(), 200);
        assert_eq!(line[0], [0.5, 64.5, 0.5]);
        assert!((line[1][1] - 65.46).abs() < 1.0e-6 && line[1][2] == 1.5);
        assert!(line[199][1] < 0.0);
    }
}
