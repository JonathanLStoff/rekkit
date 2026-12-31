//! The projector's screen (`GuiProjector`, `ContainerProjector`): where its parts are, and how
//! the map is seen in it. The view has no perspective, so every plane stays a parallelogram.

use super::hologram::GROUND;

pub const SIZE: [f32; 2] = [176.0, 234.0];
pub const SLOT: [f32; 2] = [79.0, 130.0];
pub const INVENTORY: [f32; 2] = [8.0, 152.0];
/// Where the map is seen: left, top, width, height.
pub const VIEW: [f32; 4] = [8.0, 8.0, 160.0, 138.0];
/// What the view turns about.
pub const MIDDLE: [f32; 2] = [88.0, 77.0];
/// The button that turns the map by -1 and the one that turns it by 1.
pub const BUTTONS: [[f32; 2]; 2] = [[7.0, 130.0], [152.0, 130.0]];
pub const BUTTON: f32 = 13.0;

/// Pixels to a block.
const SCALE: f32 = 90.0;
/// The size of the ball the mouse turns, in pixels.
const RADIUS: f32 = 150.0;
/// The red outline's height when the screen opens, in blocks, and how far it goes.
const MARKER: f32 = 2.0;
const MARKER_RANGE: [f32; 2] = [-5.0, 10.0];
/// The original counts 120 for a notch of the wheel, and a thousand to a block.
const NOTCH: f32 = 0.12;

pub const GREEN: u32 = 0xFF00_FF00;
pub const RED: u32 = 0xFFFF_0000;

/// The button at a place of the screen.
pub fn button(at: [f32; 2]) -> Option<i32> {
    let is_in = |corner: &[f32; 2]| (0..2).all(|i| (0.0..BUTTON).contains(&(at[i] - corner[i])));
    Some(BUTTONS.iter().position(is_in)? as i32)
}

/// By how many quarters a button turns the map.
pub fn turn_of(button: i32) -> Option<i32> {
    match button {
        0 => Some(-1),
        1 => Some(1),
        _ => None,
    }
}

type Vector = [f32; 3];
/// A turn in space: its rows.
type Turn = [Vector; 3];

fn dot(a: Vector, b: Vector) -> f32 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn applied(turn: &Turn, to: Vector) -> Vector {
    turn.map(|row| dot(row, to))
}

/// First `second`, then `first`.
fn after(first: &Turn, second: &Turn) -> Turn {
    let column = |at: usize| second.map(|row| row[at]);
    first.map(|row| std::array::from_fn(|at| dot(row, column(at))))
}

fn about_x(angle: f32) -> Turn {
    let (sin, cos) = angle.sin_cos();
    [[1.0, 0.0, 0.0], [0.0, cos, -sin], [0.0, sin, cos]]
}

fn about_y(angle: f32) -> Turn {
    let (sin, cos) = angle.sin_cos();
    [[cos, 0.0, sin], [0.0, 1.0, 0.0], [-sin, 0.0, cos]]
}

fn about([x, y, z]: Vector, angle: f32) -> Turn {
    let (sin, cos) = angle.sin_cos();
    let rest = 1.0 - cos;
    [
        [
            x * x * rest + cos,
            x * y * rest - z * sin,
            x * z * rest + y * sin,
        ],
        [
            y * x * rest + z * sin,
            y * y * rest + cos,
            y * z * rest - x * sin,
        ],
        [
            z * x * rest - y * sin,
            z * y * rest + x * sin,
            z * z * rest + cos,
        ],
    ]
}

/// How the map is looked at (`Trackball`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    turn: Turn,
    /// Where on the ball the mouse took it, and how it was turned then.
    held: Option<(Vector, Turn)>,
    /// How high the red outline is.
    pub marker: f32,
}

impl Look {
    /// `createEntityRotateMatrix`: as a player looks who is turned so, in degrees.
    fn facing([yaw, pitch]: [f32; 2]) -> Turn {
        let yaw = about_y((yaw - 180.0).to_radians());
        after(&about_x(pitch.to_radians()), &yaw)
    }

    pub fn new(player: [f32; 2]) -> Self {
        Self {
            turn: Self::facing(player),
            held: None,
            marker: MARKER,
        }
    }

    /// The middle button.
    pub fn set_back(&mut self, player: [f32; 2]) {
        self.turn = Self::facing(player);
        self.held = None;
    }

    /// The right button goes down, at a place of the screen.
    pub fn take(&mut self, at: [f32; 2]) {
        self.held = Some((on_ball(at), self.turn));
    }

    /// The mouse moved with the right button down.
    pub fn drag(&mut self, to: [f32; 2]) {
        let Some((from, turn)) = self.held else {
            return;
        };
        self.turn = turn;
        let to = on_ball(to);
        let near = dot(from, to);
        let axis = [
            from[1] * to[2] - from[2] * to[1],
            from[2] * to[0] - from[0] * to[2],
            from[0] * to[1] - from[1] * to[0],
        ];
        let length = dot(axis, axis).sqrt();
        if (near - 1.0).abs() < 1.0e-4 || length == 0.0 {
            return;
        }
        let angle = 2.0 * near.clamp(-1.0, 1.0).acos();
        self.turn = after(&about(axis.map(|part| part / length), angle), &turn);
    }

    /// The wheel, in notches.
    pub fn wheel(&mut self, notches: f32) {
        let [low, high] = MARKER_RANGE;
        self.marker = (self.marker + notches * NOTCH).clamp(low, high);
    }

    /// Whether the planes are seen from above.
    pub fn is_above(&self) -> bool {
        self.turn[2][1] >= 0.0
    }

    /// Where the corners of a plane are on the screen, in the order of `GROUND`.
    pub fn plane(&self, rotation: u8, height: f32) -> [[f32; 2]; 4] {
        let quarters = f32::from(rotation) * std::f32::consts::FRAC_PI_2;
        let turn = after(&self.turn, &about_y(quarters));
        GROUND.map(|[x, z]| {
            let [x, y, _] = applied(&turn, [x - 0.5, height - self.marker, z - 0.5]);
            [MIDDLE[0] + x * SCALE, MIDDLE[1] - y * SCALE]
        })
    }

    /// The map's planes and the outlines at 0 to 4 and at the marker, from the farthest to the
    /// nearest. `heights` are the planes' own, from the lowest up.
    pub fn sheets(&self, heights: impl IntoIterator<Item = f32>) -> Vec<(f32, Sheet)> {
        let map = heights.into_iter().enumerate();
        let mut sheets: Vec<_> = map.map(|(at, high)| (high, Sheet::Map(at))).collect();
        sheets.extend((0..=4_u8).map(|high| (f32::from(high), Sheet::Outline(GREEN))));
        sheets.push((self.marker, Sheet::Outline(RED)));
        // Those at the same height keep their order: an outline is over its plane.
        if self.is_above() {
            sheets.sort_by(|a, b| a.0.total_cmp(&b.0));
        } else {
            sheets.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        sheets
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Map(usize),
    Outline(u32),
}

/// `calculateSpherePoint`.
fn on_ball(at: [f32; 2]) -> Vector {
    let x = (at[0] - MIDDLE[0]) / RADIUS;
    let y = (MIDDLE[1] - at[1]) / RADIUS;
    let out = x * x + y * y;
    if out < 1.0 {
        [x, y, (1.0 - out).sqrt()]
    } else {
        [x / out.sqrt(), y / out.sqrt(), 0.0]
    }
}

/// The four lines round a plane, as thin quads.
pub fn outline(corners: [[f32; 2]; 4], width: f32) -> [[[f32; 2]; 4]; 4] {
    std::array::from_fn(|at| {
        let [a, b] = [corners[at], corners[(at + 1) % 4]];
        let way = [b[0] - a[0], b[1] - a[1]];
        let length = way[0].hypot(way[1]);
        let part = if length > 0.0 {
            width / 2.0 / length
        } else {
            0.0
        };
        let [x, y] = [-way[1] * part, way[0] * part];
        [
            [a[0] - x, a[1] - y],
            [a[0] + x, a[1] + y],
            [b[0] + x, b[1] + y],
            [b[0] - x, b[1] - y],
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        (0..2).all(|i| (a[i] - b[i]).abs() < 0.01)
    }

    #[test]
    fn the_buttons_are_where_they_are_drawn() {
        let turn = |at| button(at).and_then(turn_of);
        assert_eq!(turn([13.0, 136.0]), Some(-1));
        assert_eq!(turn([158.0, 136.0]), Some(1));
        assert_eq!(turn([7.0, 130.0]), Some(-1));
        assert_eq!(turn([20.0, 136.0]), None);
        assert_eq!(turn([88.0, 138.0]), None);
        assert_eq!(turn_of(7), None);
    }

    #[test]
    fn looking_down_to_the_north_the_map_lies_as_a_map_does() {
        // Yaw 180 is north: the map's north edge is at the top, its west at the left.
        let look = Look::new([180.0, 90.0]);
        let [north_west, south_west, south_east, _] = look.plane(0, 2.0);
        assert!(near(north_west, [43.0, 32.0]));
        assert!(near(south_west, [43.0, 122.0]));
        assert!(near(south_east, [133.0, 122.0]));
        assert!(look.is_above());
        assert!(!Look::new([180.0, -30.0]).is_above());
    }

    #[test]
    fn a_quarter_turns_against_the_clock_seen_from_above() {
        let look = Look::new([180.0, 90.0]);
        assert!(near(look.plane(1, 2.0)[0], [43.0, 122.0]));
        assert!(near(look.plane(2, 2.0)[0], [133.0, 122.0]));
        assert!(near(look.plane(3, 2.0)[0], [133.0, 32.0]));
    }

    #[test]
    fn what_is_higher_is_higher_on_the_screen() {
        let look = Look::new([180.0, 0.0]);
        assert!(near(look.plane(0, 3.0)[0], [43.0, -13.0]));
        assert!(near(look.plane(0, 1.0)[0], [43.0, 167.0]));
    }

    #[test]
    fn the_wheel_moves_the_marker_within_its_range() {
        let mut look = Look::new([0.0, 0.0]);
        assert_eq!(look.marker, 2.0);
        look.wheel(1.0);
        assert!((look.marker - 2.12).abs() < 1.0e-5);
        look.wheel(-100.0);
        assert_eq!(look.marker, -5.0);
        look.wheel(1000.0);
        assert_eq!(look.marker, 10.0);
    }

    #[test]
    fn a_drag_turns_and_the_middle_button_sets_back() {
        let start = Look::new([180.0, 0.0]);
        let mut look = start;
        look.drag([120.0, 77.0]);
        assert_eq!(look, start, "nothing holds it");
        look.take([88.0, 77.0]);
        look.drag([88.0, 77.0]);
        assert_eq!(look.turn, start.turn);
        // To half the radius: 30 degrees on the ball, which are 60 of the map.
        look.drag([163.0, 77.0]);
        let front = applied(&look.turn, [0.0, 0.0, 1.0]);
        assert!((front[0] - 60_f32.to_radians().sin()).abs() < 0.001);
        assert!((front[2] - 0.5).abs() < 0.001);
        // Back where it was taken it is as before, and far out nothing breaks.
        look.drag([88.0, 77.0]);
        assert_eq!(look.turn, start.turn);
        look.take([-900.0, 77.0]);
        look.drag([900.0, 77.0]);
        assert!(look.turn.iter().flatten().all(|part| part.is_finite()));
        look.set_back([180.0, 0.0]);
        assert_eq!(look, start);
    }

    #[test]
    fn a_turn_stays_a_turn() {
        let mut look = Look::new([33.0, 12.0]);
        for at in 0..200_u8 {
            look.take([f32::from(at), 20.0]);
            look.drag([90.0, f32::from(at)]);
        }
        for row in look.turn {
            assert!((dot(row, row) - 1.0).abs() < 0.01);
        }
    }

    #[test]
    fn the_nearest_is_drawn_last() {
        let kinds = |look: &Look| -> Vec<Sheet> {
            let sheets = look.sheets([1.0, 1.5]);
            sheets.into_iter().map(|(_, sheet)| sheet).collect()
        };
        let (green, red) = (Sheet::Outline(GREEN), Sheet::Outline(RED));
        let [low, high] = [Sheet::Map(0), Sheet::Map(1)];
        let above = kinds(&Look::new([0.0, 45.0]));
        assert_eq!(above, [green, low, green, high, green, red, green, green]);
        let below = kinds(&Look::new([0.0, -45.0]));
        assert_eq!(below, [green, green, green, red, high, low, green, green]);
    }

    #[test]
    fn an_outline_has_its_width() {
        let lines = outline([[0.0, 0.0], [0.0, 10.0], [10.0, 10.0], [10.0, 0.0]], 1.0);
        assert_eq!(
            lines[0],
            [[0.5, 0.0], [-0.5, 0.0], [-0.5, 10.0], [0.5, 10.0]]
        );
        let flat = outline([[3.0, 3.0]; 4], 1.0);
        assert!(flat.iter().flatten().flatten().all(|part| *part == 3.0));
    }
}
