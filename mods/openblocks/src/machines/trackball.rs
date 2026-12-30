//! The cube of a side selector, turned by the mouse (`Trackball`, `SidePicker`). Seen: x to the
//! right, y up, z to who looks. The cube's own axes are the world's, its middle is the origin.

use super::sides::Direction;

/// Rows.
type Turn = [[f64; 3]; 3];

/// Pixels a block is wide (`createSideSelector`).
pub const SCALE: f64 = 40.0;
/// How far from its start the mouse turns the cube by a half (`TrackballWrapper`).
const RADIUS: f64 = 40.0;

const NORMALS: [[f64; 3]; 6] = [
    [0.0, -1.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, -1.0],
    [0.0, 0.0, 1.0],
    [-1.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
];

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn times(a: Turn, b: Turn) -> Turn {
    let column = |i: usize| [b[0][i], b[1][i], b[2][i]];
    a.map(|row| std::array::from_fn(|i| dot(row, column(i))))
}

fn about(axis: [f64; 3], angle: f64) -> Turn {
    let (sin, cos) = angle.sin_cos();
    let [x, y, z] = axis;
    let rest = 1.0 - cos;
    [
        [
            x * x * rest + cos,
            x * y * rest - z * sin,
            x * z * rest + y * sin,
        ],
        [
            x * y * rest + z * sin,
            y * y * rest + cos,
            y * z * rest - x * sin,
        ],
        [
            x * z * rest - y * sin,
            y * z * rest + x * sin,
            z * z * rest + cos,
        ],
    ]
}

/// The point of a ball under the mouse.
fn on_ball([x, y]: [f64; 2]) -> [f64; 3] {
    let far = x * x + y * y;
    if far < 1.0 {
        [x, y, (1.0 - far).sqrt()]
    } else {
        let long = far.sqrt();
        [x / long, y / long, 0.0]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trackball {
    last: Turn,
    now: Turn,
    start: Option<[f64; 3]>,
}

impl Trackball {
    /// The cube as the block stands before a player who looks this way.
    pub fn seen_by(yaw: f32, pitch: f32) -> Self {
        let up = about([0.0, 1.0, 0.0], (f64::from(yaw) - 180.0).to_radians());
        let over = about([1.0, 0.0, 0.0], f64::from(pitch).to_radians());
        let turn = times(over, up);
        Self {
            last: turn,
            now: turn,
            start: None,
        }
    }

    /// The button went down; `at` is in pixels to the right and down from the ball's middle.
    pub fn grab(&mut self, at: [f64; 2]) {
        self.last = self.now;
        self.start = Some(on_ball([at[0] / RADIUS, -at[1] / RADIUS]));
    }

    pub fn drag(&mut self, at: [f64; 2]) {
        let Some(start) = self.start else {
            return;
        };
        let to = on_ball([at[0] / RADIUS, -at[1] / RADIUS]);
        let near = dot(start, to);
        let axis = [
            start[1] * to[2] - start[2] * to[1],
            start[2] * to[0] - start[0] * to[2],
            start[0] * to[1] - start[1] * to[0],
        ];
        let long = dot(axis, axis).sqrt();
        self.now = if (near - 1.0).abs() < 1.0e-4 || long < 1.0e-9 {
            self.last
        } else {
            let angle = 2.0 * near.clamp(-1.0, 1.0).acos();
            times(about(axis.map(|v| v / long), angle), self.last)
        };
    }

    /// Where a point of the cube is seen, in blocks.
    pub fn seen(&self, point: [f32; 3]) -> [f32; 3] {
        let point = point.map(f64::from);
        self.now.map(|row| dot(row, point) as f32)
    }

    fn normal(&self, side: Direction) -> [f64; 3] {
        self.now.map(|row| dot(row, NORMALS[side as usize]))
    }

    pub fn faces_us(&self, side: Direction) -> bool {
        self.normal(side)[2] > 1.0e-6
    }

    /// The side under the mouse, `at` pixels to the right and down from the cube's middle.
    pub fn side_at(&self, at: [f64; 2]) -> Option<Direction> {
        let (x, y) = (at[0] / SCALE, -at[1] / SCALE);
        Direction::ALL.into_iter().find(|&side| {
            if !self.faces_us(side) {
                return false;
            }
            let normal = self.normal(side);
            let z = (0.5 - normal[0] * x - normal[1] * y) / normal[2];
            let hit = [x, y, z];
            (0..3)
                .map(|i| dot([self.now[0][i], self.now[1][i], self.now[2][i]], hit))
                .all(|own| own.abs() <= 0.5 + 1.0e-6)
        })
    }
}

/// The corners of a side of the cube, against the clock as seen from outside.
pub fn corners(side: Direction) -> [[f32; 3]; 4] {
    let (l, h) = (-0.5, 0.5);
    match side {
        Direction::Down => [[l, l, h], [l, l, l], [h, l, l], [h, l, h]],
        Direction::Up => [[l, h, l], [l, h, h], [h, h, h], [h, h, l]],
        Direction::North => [[h, h, l], [h, l, l], [l, l, l], [l, h, l]],
        Direction::South => [[l, h, h], [l, l, h], [h, l, h], [h, h, h]],
        Direction::West => [[l, h, l], [l, l, l], [l, l, h], [l, h, h]],
        Direction::East => [[h, h, h], [h, l, h], [h, l, l], [h, h, l]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_sees_the_side_they_look_at() {
        for (yaw, side) in [
            (0.0, Direction::North),
            (90.0, Direction::East),
            (180.0, Direction::South),
            (-90.0, Direction::West),
        ] {
            let ball = Trackball::seen_by(yaw, 0.0);
            assert_eq!(ball.side_at([0.0, 0.0]), Some(side));
            assert_eq!(ball.side_at([19.0, -19.0]), Some(side));
            assert_eq!(ball.side_at([21.0, 0.0]), None);
        }
        let down = Trackball::seen_by(0.0, 90.0);
        assert_eq!(down.side_at([0.0, 0.0]), Some(Direction::Up));
        let up = Trackball::seen_by(0.0, -90.0);
        assert_eq!(up.side_at([0.0, 0.0]), Some(Direction::Down));
    }

    #[test]
    fn who_looks_south_and_down_has_the_west_to_the_right() {
        let ball = Trackball::seen_by(0.0, 45.0);
        assert!(ball.seen([-0.5, 0.0, 0.0])[0] > 0.49);
        assert_eq!(ball.side_at([0.0, -14.0]), Some(Direction::Up));
        assert_eq!(ball.side_at([0.0, 14.0]), Some(Direction::North));
    }

    #[test]
    fn a_drag_turns_the_cube_and_the_next_one_goes_on_from_there() {
        let mut ball = Trackball::seen_by(0.0, 0.0);
        ball.drag([30.0, 0.0]);
        assert_eq!(ball, Trackball::seen_by(0.0, 0.0), "nothing holds it");
        // A quarter of the ball is half a turn: 45 degrees of the ball are 90 of the cube.
        let eighth = 40.0 * std::f64::consts::FRAC_1_SQRT_2;
        ball.grab([0.0, 0.0]);
        ball.drag([eighth, 0.0]);
        assert_eq!(ball.side_at([0.0, 0.0]), Some(Direction::East));
        ball.grab([0.0, 0.0]);
        ball.drag([0.0, eighth]);
        assert_eq!(ball.side_at([0.0, 0.0]), Some(Direction::Up));
        // Far outside the ball no number breaks.
        ball.drag([4000.0, -4000.0]);
        assert!(ball
            .seen([0.5; 3])
            .into_iter()
            .all(|v| v.is_finite() && v.abs() < 0.87));
    }

    #[test]
    fn at_most_three_sides_face_us_and_their_corners_turn_against_the_clock() {
        let ball = Trackball::seen_by(33.0, 21.0);
        let mut seen = 0;
        for side in Direction::ALL {
            let [a, b, c, _] = corners(side).map(|corner| ball.seen(corner));
            let turn = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
            assert_eq!(turn > 0.0, ball.faces_us(side), "{side:?}");
            seen += usize::from(ball.faces_us(side));
        }
        assert_eq!(seen, 3);
    }
}
