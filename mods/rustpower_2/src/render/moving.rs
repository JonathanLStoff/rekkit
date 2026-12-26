//! What a machine's renderer draws while it runs or by what is beside it: the pump's slide
//! (`TilePumpRenderer`) and the flanges of a pipe (`RenderPipe.renderFlanges`).

use crate::Direction;

/// A face to draw: its corners in blocks, from the top left against the clock as seen from its
/// front, and where in its sprite it is, in pixels.
pub type Quad = ([[f32; 3]; 4], [f32; 4]);

/// The ticks of a pump's stroke, out and back.
pub const STROKE: i64 = 16;

/// How far the slide stands from the back of the pump, in blocks, `age` ticks into its strokes.
pub fn slide(age: f32) -> f32 {
    let at = age.rem_euclid(STROKE as f32);
    let out = if at > 8.0 { 16.0 - at } else { at };
    0.375 + 0.3125 * out / 8.0
}

/// The side of the box `lo` to `hi` (in pixels) that faces `normal`, with `down` of the sprite
/// along `along`.
fn side(lo: [f32; 3], hi: [f32; 3], normal: [i32; 3], along: [i32; 3], uv: [f32; 4]) -> Quad {
    let across = [
        normal[1] * along[2] - normal[2] * along[1],
        normal[2] * along[0] - normal[0] * along[2],
        normal[0] * along[1] - normal[1] * along[0],
    ];
    let corner = |a: i32, c: i32| {
        std::array::from_fn(|i| {
            let way = normal[i] + a * along[i] + c * across[i];
            (if way > 0 { hi[i] } else { lo[i] }) / 16.0
        })
    };
    let corners = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)];
    (corners, uv)
}

/// The collar of a pipe's end towards `d`: a plate two pixels thick.
pub fn flange(d: Direction) -> [Quad; 6] {
    const FACE: [f32; 4] = [4.0, 4.0, 12.0, 12.0];
    const RIM: [f32; 4] = [4.0, 14.0, 12.0, 16.0];
    let out = d.offset();
    let (mut lo, mut hi) = ([4.0; 3], [12.0; 3]);
    for i in 0..3 {
        match out[i] {
            1 => (lo[i], hi[i]) = (14.0, 16.0),
            -1 => (lo[i], hi[i]) = (0.0, 2.0),
            _ => {}
        }
    }
    let axis = out.iter().position(|&c| c != 0).unwrap_or(1);
    let unit = |i: usize, by: i32| std::array::from_fn(|k| if k == i { by } else { 0 });
    let (b, c) = ((axis + 1) % 3, (axis + 2) % 3);
    [
        side(lo, hi, unit(axis, 1), unit(b, 1), FACE),
        side(lo, hi, unit(axis, -1), unit(b, 1), FACE),
        side(lo, hi, unit(b, 1), unit(axis, 1), RIM),
        side(lo, hi, unit(b, -1), unit(axis, 1), RIM),
        side(lo, hi, unit(c, 1), unit(axis, 1), RIM),
        side(lo, hi, unit(c, -1), unit(axis, 1), RIM),
    ]
}

/// The pump's slide at the back of a pump whose front is to the north, for `slide` to move
/// forward: its face plates are cut from one sprite and its edges from another.
pub fn pump_slide() -> [(bool, Quad); 6] {
    const PLATE: [f32; 4] = [3.0, 3.0, 13.0, 13.0];
    const EDGE: [f32; 4] = [3.0, 13.0, 13.0, 16.0];
    let (lo, hi) = ([3.0, 5.0, 13.0], [13.0, 15.0, 16.0]);
    let (up, north) = ([0, 1, 0], [0, 0, -1]);
    [
        (true, side(lo, hi, [0, 0, -1], [0, -1, 0], PLATE)),
        (true, side(lo, hi, [0, 0, 1], [0, -1, 0], PLATE)),
        (false, side(lo, hi, up, [0, 0, 1], EDGE)),
        (false, side(lo, hi, [0, -1, 0], [0, 0, 1], EDGE)),
        (false, side(lo, hi, [1, 0, 0], north.map(|c: i32| -c), EDGE)),
        (
            false,
            side(lo, hi, [-1, 0, 0], north.map(|c: i32| -c), EDGE),
        ),
    ]
}

/// The sprites of the slide's plates and edges.
pub const PLATE: &str = "rustpower_2:block/machine1_041";
pub const EDGE: &str = "rustpower_2:block/machine1_042";

/// The axis and degrees that turn what is drawn with its front to the north to face `front`.
pub fn turn(front: &str) -> ([f32; 3], f32) {
    match front {
        "up" => ([1.0, 0.0, 0.0], 90.0),
        "down" => ([1.0, 0.0, 0.0], -90.0),
        "west" => ([0.0, 1.0, 0.0], 90.0),
        "south" => ([0.0, 1.0, 0.0], 180.0),
        "east" => ([0.0, 1.0, 0.0], -90.0),
        _ => ([0.0, 1.0, 0.0], 0.0),
    }
}

/// Which ends of a pipe joined on the sides `joined` (a bit for each direction) have a flange:
/// all of them where it turns or branches, and those at a neighbour that has one there.
pub fn flanges(joined: u8, beside: impl Fn(usize) -> bool) -> u8 {
    let straight = matches!(joined, 0b11 | 0b1100 | 0b11_0000);
    let own = if straight || joined.count_ones() == 1 {
        0
    } else {
        joined
    };
    (0..6)
        .filter(|&i| joined >> i & 1 != 0 && beside(i))
        .fold(own, |all, i| all | 1 << i)
}

/// What turns a wind turbine's blades: they were at `phase` at the game time `at`, and go on by
/// `rate` a tick.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Spin {
    pub phase: i64,
    pub at: i64,
    pub rate: i64,
}

impl Spin {
    /// One turn, at four millionths of a radian for each step.
    const TURN: f64 = std::f64::consts::TAU / 4.0e-6;

    /// The spin from `now` on for blades of speed `speed`; None if it goes on as it does.
    pub fn changed(self, now: i64, speed: i32, brakes: bool) -> Option<Self> {
        let speed = i64::from(speed);
        let rate = if brakes { speed / 10 } else { speed };
        let phase = self.phase + self.rate * (now - self.at);
        (rate != self.rate).then_some(Self {
            phase: phase.rem_euclid(Self::TURN as i64),
            at: now,
            rate,
        })
    }

    /// The degrees turned at `time` and a part of a tick.
    pub fn degrees(self, time: i64, partial: f32) -> f32 {
        let after = (time - self.at) as f64 + f64::from(partial);
        let steps = self.phase as f64 + self.rate as f64 * after;
        (360.0 * (steps / Self::TURN).fract()) as f32
    }
}

/// How high the blulectric engine's plate stands and how far its gear has turned, in blocks and
/// degrees, `age` ticks into a stroke of `speed` ticks out and as many back
/// (`TileBlueEngineRenderer`).
pub fn engine(age: f32, speed: f32) -> (f32, f32) {
    let f = if speed > 0.0 {
        (age / speed).rem_euclid(2.0)
    } else {
        0.0
    };
    let lift = 0.1875 * (0.5 - 0.5 * (std::f32::consts::PI * f).cos());
    (lift, 90.0 * f)
}

/// The faces of some of the engine's parts, moved by `by`, and the sprite each is cut from.
pub fn engine_part(
    part: &[super::engine_parts::Part],
    by: [f32; 3],
) -> impl Iterator<Item = (Quad, String)> + '_ {
    part.iter().map(move |&(corners, uv, sprite)| {
        let corners = corners.map(|c| std::array::from_fn(|i| f32::from(c[i]) / 256.0 + by[i]));
        let sprite = format!("rustpower_2:block/compat1_{sprite:03}");
        ((corners, uv.map(f32::from)), sprite)
    })
}

/// The axis and degrees that lay what stands upright towards `front`.
pub fn lay(front: &str) -> ([f32; 3], f32) {
    match front {
        "north" => ([1.0, 0.0, 0.0], -90.0),
        "south" => ([1.0, 0.0, 0.0], 90.0),
        "east" => ([0.0, 0.0, 1.0], -90.0),
        "west" => ([0.0, 0.0, 1.0], 90.0),
        _ => ([1.0, 0.0, 0.0], 0.0),
    }
}

/// Where a turbine whose front faces `front` draws: min and max from its own corner, in blocks.
pub fn reach(kind: u8, front: &str) -> Option<[f32; 6]> {
    match (kind, front) {
        (1, _) => Some([-2.6, 0.0, -2.6, 3.6, 9.0, 3.6]),
        (2, "north") => Some([-7.6, -7.6, -1.5, 8.6, 8.6, 1.0]),
        (2, "south") => Some([-7.6, -7.6, 0.0, 8.6, 8.6, 2.5]),
        (2, "west") => Some([-1.5, -7.6, -7.6, 1.0, 8.6, 8.6]),
        (2, _) => Some([0.0, -7.6, -7.6, 2.5, 8.6, 8.6]),
        _ => None,
    }
}

/// The faces of a rotor (`wmt` 1 the turbine, 2 the windmill) and their dye.
pub fn rotor(kind: u8) -> impl Iterator<Item = (Quad, u32)> {
    use super::blades::{TURBINE, WINDMILL};
    let faces: &[_] = match kind {
        1 => &TURBINE,
        2 => &WINDMILL,
        _ => &[],
    };
    faces.iter().map(|&(corners, uv, red)| {
        let corners = corners.map(|[x, y, z]| {
            let [x, y, z] = [x, y, z].map(|c| f32::from(c) / 256.0);
            [x + 0.5, y + 0.875, z + 0.5]
        });
        let dye = if red { 0x00FF_1A1A } else { 0x00FF_FFFF };
        ((corners, uv.map(|c| f32::from(c) / 16.0)), dye)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normal([a, b, c, _]: [[f32; 3]; 4]) -> [i32; 3] {
        let e: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let f: [f32; 3] = std::array::from_fn(|i| c[i] - b[i]);
        [
            e[1] * f[2] - e[2] * f[1],
            e[2] * f[0] - e[0] * f[2],
            e[0] * f[1] - e[1] * f[0],
        ]
        .map(|v| if v.abs() < 1e-6 { 0 } else { v.signum() as i32 })
    }

    #[test]
    fn a_flange_is_a_closed_plate_at_its_end() {
        for d in Direction::ALL {
            let quads = flange(d);
            let sum = quads.iter().fold([0; 3], |s, (q, _)| {
                let n = normal(*q);
                assert_eq!(n.iter().map(|c| c.abs()).sum::<i32>(), 1);
                std::array::from_fn(|i| s[i] + n[i])
            });
            assert_eq!(sum, [0; 3], "a face each way");
            let out = d.offset();
            for (corners, _) in quads {
                // Every corner lies in the outer two pixels of the block.
                for p in corners {
                    let far: f32 = (0..3).map(|i| (p[i] - 0.5) * out[i] as f32).sum();
                    assert!((0.375..=0.5).contains(&far), "{d:?} {p:?}");
                }
            }
        }
    }

    #[test]
    fn the_slide_goes_out_and_back() {
        assert_eq!(slide(0.0), 0.375);
        assert_eq!(slide(8.0), 0.6875);
        assert_eq!(slide(4.0), slide(12.0));
        assert_eq!(slide(16.0), 0.375);
        for (_, (corners, _)) in pump_slide() {
            for p in corners {
                assert!(p[2] >= 13.0 / 16.0 && p[2] <= 1.0);
            }
        }
    }

    #[test]
    fn flanges_stand_where_pipes_turn_or_meet_a_machine() {
        let none = |_| false;
        assert_eq!(flanges(0b11, none), 0, "a straight run");
        assert_eq!(flanges(0b1, none), 0, "an end");
        assert_eq!(flanges(0b101, none), 0b101, "a bend");
        assert_eq!(flanges(0b1101, none), 0b1101, "a branch");
        assert_eq!(flanges(0b11, |i| i == 1), 0b10, "a grate above");
        assert_eq!(flanges(0b1, |_| true), 0b1, "only where it is joined");
    }

    #[test]
    fn blades_turn_on_without_a_jump() {
        let spin = Spin::default().changed(100, 5000, false).unwrap();
        assert_eq!(spin.rate, 5000);
        assert_eq!(spin.changed(200, 5000, false), None);
        let braked = spin.changed(150, 5000, true).unwrap();
        assert_eq!(braked.rate, 500);
        assert!((braked.degrees(150, 0.0) - spin.degrees(150, 0.0)).abs() < 0.01);
        assert!(spin.degrees(110, 0.5) > spin.degrees(110, 0.0));
    }

    #[test]
    fn the_rotors_fill_their_room() {
        let far = |kind, i: usize| {
            let all = rotor(kind).flat_map(|((corners, _), _)| corners);
            all.map(|p| p[i]).fold(0.0, f32::max)
        };
        assert_eq!(far(1, 1), 8.875);
        assert_eq!(far(2, 0), 8.5);
        assert_eq!(far(2, 1), 1.875);
        for kind in [1, 2] {
            assert!(rotor(kind).all(|((_, uv), _)| uv.iter().all(|c| (0.0..=16.0).contains(c))));
            assert!(rotor(kind).any(|(_, dye)| dye != 0x00FF_FFFF));
        }
    }
}
