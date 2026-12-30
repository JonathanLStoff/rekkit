//! The buttons on a guide's faces (`BlockGuide`): where they are and what each one does. The
//! original has no screen for a guide; a click counts where the crosshair points.

/// One of the guide's own six sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HalfAxis {
    /// 0, 1 or 2: x, y or z.
    pub axis: usize,
    pub positive: bool,
}

impl HalfAxis {
    pub fn opposite(self) -> Self {
        Self {
            positive: !self.positive,
            ..self
        }
    }
}

const fn half(axis: usize, positive: bool) -> HalfAxis {
    HalfAxis { axis, positive }
}

const WEST: HalfAxis = half(0, false);
const EAST: HalfAxis = half(0, true);
const DOWN: HalfAxis = half(1, false);
const UP: HalfAxis = half(1, true);
const NORTH: HalfAxis = half(2, false);
const SOUTH: HalfAxis = half(2, true);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// This side reaches one farther or less far.
    Step(HalfAxis, i32),
    /// The opposite side reaches as far as this one.
    Copy(HalfAxis),
    /// The next shape or the one before.
    Mode(i32),
    /// The block turns around its own top, or the other way round.
    Turn { around_top: bool },
}

/// A place on a face's texture: left, top, width and height in texels.
type Spot = [u8; 4];

/// The buttons of a side face; `right` is the side to the right of who looks at it.
fn on_side(right: HalfAxis) -> [(Spot, Act); 12] {
    let left = right.opposite();
    [
        ([4, 1, 3, 3], Act::Step(UP, -1)),
        ([9, 1, 3, 3], Act::Step(UP, 1)),
        ([6, 4, 4, 2], Act::Copy(UP)),
        ([12, 4, 3, 3], Act::Step(right, -1)),
        ([12, 9, 3, 3], Act::Step(right, 1)),
        ([10, 6, 2, 4], Act::Copy(right)),
        ([9, 12, 3, 3], Act::Step(DOWN, -1)),
        ([4, 12, 3, 3], Act::Step(DOWN, 1)),
        ([6, 10, 4, 2], Act::Copy(DOWN)),
        ([1, 9, 3, 3], Act::Step(left, -1)),
        ([1, 4, 3, 3], Act::Step(left, 1)),
        ([4, 6, 2, 4], Act::Copy(left)),
    ]
}

/// The buttons of the top and of the bottom.
const ON_TOP: [(Spot, Act); 4] = [
    ([1, 3, 4, 11], Act::Turn { around_top: false }),
    ([11, 3, 4, 11], Act::Turn { around_top: true }),
    ([5, 2, 6, 3], Act::Mode(1)),
    ([5, 8, 6, 3], Act::Mode(-1)),
];

const FACES: [HalfAxis; 6] = [UP, NORTH, SOUTH, EAST, WEST, DOWN];

/// How far a button's box stands out of its face and goes into it.
const DEPTH: f64 = 0.01;

/// The side to the right of who looks at a side face (`ForgeDirection#getRotation`).
fn right_of(face: HalfAxis) -> HalfAxis {
    match face {
        NORTH => WEST,
        SOUTH => EAST,
        WEST => SOUTH,
        _ => NORTH,
    }
}

/// A point of a face's texture in the guide's own space, `height` out of the face.
///
/// The original makes its buttons in the block's constructor, before it is told how the block turns,
/// so they lie as on a block that does not turn (`BlockRotationMode.NONE`). That differs on the
/// bottom alone: there each button is the mirror image of the picture on it.
fn point(face: HalfAxis, [u, v]: [f64; 2], height: f64) -> [f64; 3] {
    let out = if face.positive { 1.0 + height } else { -height };
    match face {
        UP | DOWN => [u, out, v],
        NORTH => [1.0 - u, 1.0 - v, out],
        SOUTH => [u, 1.0 - v, out],
        EAST => [out, 1.0 - v, 1.0 - u],
        _ => [out, 1.0 - v, u],
    }
}

/// The low and the high corner of a box in the guide's own space.
pub type Corners = [[f64; 3]; 2];

fn corners(face: HalfAxis, [left, top, width, height]: Spot) -> Corners {
    let part = |texels: u8| f64::from(texels) / 16.0;
    let a = point(face, [part(left), part(top)], -DEPTH);
    let b = point(face, [part(left + width), part(top + height)], DEPTH);
    [
        std::array::from_fn(|i| a[i].min(b[i])),
        std::array::from_fn(|i| a[i].max(b[i])),
    ]
}

/// The button at a point of the guide's own space, with its box. The rim of a face has none.
pub fn button_at(at: [f64; 3]) -> Option<(Act, Corners)> {
    let holds = |[low, high]: &Corners| (0..3).all(|i| low[i] < at[i] && at[i] < high[i]);
    let face = FACES
        .into_iter()
        .find(|face| holds(&corners(*face, [1, 1, 14, 14])))?;
    let find = |buttons: &[(Spot, Act)]| {
        buttons
            .iter()
            .map(|(spot, act)| (*act, corners(face, *spot)))
            .find(|(_, corners)| holds(corners))
    };
    if face.axis == 1 {
        find(&ON_TOP)
    } else {
        find(&on_side(right_of(face)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(at: [f64; 3]) -> Option<Act> {
        button_at(at).map(|(act, _)| act)
    }

    #[test]
    fn every_button_answers_at_its_middle() {
        for face in FACES {
            let buttons = if face.axis == 1 {
                ON_TOP.to_vec()
            } else {
                on_side(right_of(face)).to_vec()
            };
            for (spot, wanted) in buttons {
                let [low, high] = corners(face, spot);
                let middle = std::array::from_fn(|i| (low[i] + high[i]) / 2.0);
                assert_eq!(act(middle), Some(wanted), "{face:?} {spot:?}");
            }
        }
    }

    #[test]
    fn the_north_face_as_who_looks_at_it_sees_it() {
        // Left of its viewer is east, so the texture's left is the high x.
        let at = |u: f64, v: f64| act([1.0 - u / 16.0, 1.0 - v / 16.0, 0.0]);
        assert_eq!(at(10.5, 2.5), Some(Act::Step(UP, 1)));
        assert_eq!(at(5.5, 2.5), Some(Act::Step(UP, -1)));
        assert_eq!(at(8.0, 5.0), Some(Act::Copy(UP)));
        assert_eq!(at(13.5, 10.5), Some(Act::Step(WEST, 1)));
        assert_eq!(at(2.5, 5.5), Some(Act::Step(EAST, 1)));
        assert_eq!(at(8.0, 11.0), Some(Act::Copy(DOWN)));
    }

    #[test]
    fn the_right_side_is_right_of_who_looks() {
        assert_eq!(act([10.5 / 16.0, 13.5 / 16.0, 1.0]), Some(Act::Step(UP, 1)));
        assert_eq!(
            act([13.5 / 16.0, 5.5 / 16.0, 1.0]),
            Some(Act::Step(EAST, 1))
        );
        assert_eq!(
            act([0.0, 5.5 / 16.0, 13.5 / 16.0]),
            Some(Act::Step(SOUTH, 1))
        );
        assert_eq!(
            act([1.0, 5.5 / 16.0, 2.5 / 16.0]),
            Some(Act::Step(NORTH, 1))
        );
    }

    #[test]
    fn top_and_bottom_turn_and_change_the_shape() {
        for y in [0.0, 1.0] {
            let at = |x: f64, z: f64| act([x / 16.0, y, z / 16.0]);
            assert_eq!(at(3.0, 8.0), Some(Act::Turn { around_top: false }));
            assert_eq!(at(13.0, 8.0), Some(Act::Turn { around_top: true }));
            assert_eq!(at(8.0, 3.0), Some(Act::Mode(1)));
            assert_eq!(at(8.0, 9.0), Some(Act::Mode(-1)));
        }
    }

    #[test]
    fn beside_the_buttons_is_nothing() {
        // The middle of a side, the rim, and a point inside the block.
        assert_eq!(act([0.5, 0.5, 0.0]), None);
        assert_eq!(act([0.03, 0.5, 0.0]), None);
        assert_eq!(act([0.5, 0.7, 0.1]), None);
        assert_eq!(act([0.5, 1.0, 0.95]), None);
    }

    #[test]
    fn a_box_is_two_hundredths_deep() {
        let (_, [low, high]) = button_at([0.5, 11.0 / 16.0, 0.0]).unwrap();
        assert_eq!((low[2], high[2]), (-DEPTH, DEPTH));
        assert_eq!((low[0], high[0]), (6.0 / 16.0, 10.0 / 16.0));
        assert_eq!((low[1], high[1]), (10.0 / 16.0, 12.0 / 16.0));
    }
}
