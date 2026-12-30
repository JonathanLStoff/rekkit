//! What a guide keeps (`TileEntityGuide`): how far its shape reaches to each side, which shape and
//! which colour, and what a click changes.

use std::sync::{Arc, Mutex, PoisonError};

use super::block_model::Orientation;
use super::controls::{Act, HalfAxis};
use super::shape_polygons::polygon;
use super::shape_solids::{axes, cuboid, cylinder, planes, sphere, unique, Bounds, Cell};

/// The names the original saves and drops with the item, x, y and z of each side.
const POS: [&str; 3] = ["PosX", "PosY", "PosZ"];
const NEG: [&str; 3] = ["NegX", "NegY", "NegZ"];
const MODE: &str = "Mode";
const COLOUR: &str = "Color";

/// How far a new guide reaches to every side.
const REACH: i32 = 8;
const WHITE: u32 = 0x00FF_FFFF;

/// `GuideShape`, in the order the original counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Shape {
    #[default]
    Sphere,
    Cylinder,
    Cuboid,
    FullCuboid,
    Dome,
    Triangle,
    Pentagon,
    Hexagon,
    Octagon,
    Axes,
    Planes,
}

const SHAPES: [(Shape, &str); 11] = [
    (Shape::Sphere, "sphere"),
    (Shape::Cylinder, "cylinder"),
    (Shape::Cuboid, "cuboid"),
    (Shape::FullCuboid, "full_cuboid"),
    (Shape::Dome, "dome"),
    (Shape::Triangle, "triangle"),
    (Shape::Pentagon, "pentagon"),
    (Shape::Hexagon, "hexagon"),
    (Shape::Octagon, "octagon"),
    (Shape::Axes, "axes"),
    (Shape::Planes, "planes"),
];

impl Shape {
    /// By its saved number.
    pub fn numbered(number: i32) -> Option<Self> {
        let at = usize::try_from(number).ok()?;
        SHAPES.get(at).map(|(shape, _)| *shape)
    }

    pub fn number(self) -> i32 {
        self as i32
    }

    /// The key of its name for the player.
    pub fn key(self) -> String {
        format!("openblocks.misc.shape.{}", SHAPES[self as usize].1)
    }

    fn step(self, by: i32) -> Self {
        let count = SHAPES.len() as i32;
        SHAPES[(self.number() + by).rem_euclid(count) as usize].0
    }

    fn generate(self, bounds: &Bounds, mut set: impl FnMut(Cell)) {
        let set = &mut set;
        match self {
            Self::Sphere => sphere(bounds, false, set),
            Self::Dome => sphere(bounds, true, set),
            Self::Cylinder => cylinder(bounds, set),
            Self::Cuboid => cuboid(bounds, false, set),
            Self::FullCuboid => cuboid(bounds, true, set),
            Self::Triangle => polygon(bounds, 3, set),
            Self::Pentagon => polygon(bounds, 5, set),
            Self::Hexagon => polygon(bounds, 6, set),
            Self::Octagon => polygon(bounds, 8, set),
            Self::Axes => axes(bounds, set),
            Self::Planes => planes(bounds, set),
        }
    }
}

/// What a click changed, and so what the player is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Changed {
    Size,
    Mode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Guide {
    /// How far it reaches down each axis, 0 or more.
    neg: [i32; 3],
    /// How far it reaches up each axis.
    pos: [i32; 3],
    pub mode: Shape,
    /// 0xRRGGBB.
    pub colour: u32,
}

impl Default for Guide {
    fn default() -> Self {
        Self {
            neg: [REACH; 3],
            pos: [REACH; 3],
            mode: Shape::default(),
            colour: WHITE,
        }
    }
}

impl Guide {
    /// From what a block or an item saved. What is missing or makes no sense is as in a new guide,
    /// and no side reaches farther than `cap` (`guide.maxHalfAxis`).
    pub fn read(number: impl Fn(&str) -> Option<i32>, cap: i32) -> Self {
        let plain = Self::default();
        let side = |name: &str| number(name).unwrap_or(REACH).clamp(0, cap);
        Self {
            neg: NEG.map(side),
            pos: POS.map(side),
            mode: number(MODE).and_then(Shape::numbered).unwrap_or(plain.mode),
            colour: number(COLOUR).map_or(plain.colour, |colour| colour as u32 & WHITE),
        }
    }

    pub fn written(&self) -> [(&'static str, i32); 8] {
        let side = |i: usize| (POS[i], self.pos[i]);
        let other = |i: usize| (NEG[i], self.neg[i]);
        [
            side(0),
            side(1),
            side(2),
            other(0),
            other(1),
            other(2),
            (MODE, self.mode.number()),
            (COLOUR, self.colour as i32),
        ]
    }

    /// Whether both have the same shape, whatever their colours.
    pub fn same_shape(&self, other: &Self) -> bool {
        (self.neg, self.pos, self.mode) == (other.neg, other.pos, other.mode)
    }

    /// The low and the high corner, as the player is told them.
    pub fn corners(&self) -> [i32; 6] {
        let [x, y, z] = self.neg.map(|v| -v);
        let [a, b, c] = self.pos;
        [x, y, z, a, b, c]
    }

    /// All six sides at once, as the original lets a computer do. Each one is checked by itself,
    /// where the original looked at the low side in place of the high one for y and z.
    pub fn set_size(&mut self, neg: [i32; 3], pos: [i32; 3], cap: i32) -> Result<(), &'static str> {
        for (values, names) in [(neg, NEG), (pos, POS)] {
            if let Some(i) = values.iter().position(|v| !(0..=cap).contains(v)) {
                return Err(names[i]);
            }
        }
        (self.neg, self.pos) = (neg, pos);
        Ok(())
    }

    fn side(&mut self, axis: HalfAxis) -> &mut i32 {
        let sides = if axis.positive {
            &mut self.pos
        } else {
            &mut self.neg
        };
        &mut sides[axis.axis]
    }

    /// What a button does; none when it changes nothing here. A turn is the block's, not ours.
    pub fn press(&mut self, act: Act, cap: i32) -> Option<Changed> {
        match act {
            Act::Step(axis, by) => {
                let side = self.side(axis);
                let next = *side + by;
                if !(0..=cap).contains(&next) {
                    return None;
                }
                *side = next;
                Some(Changed::Size)
            }
            Act::Copy(axis) => {
                *self.side(axis.opposite()) = *self.side(axis);
                Some(Changed::Size)
            }
            Act::Mode(by) => {
                self.mode = self.mode.step(by);
                Some(Changed::Mode)
            }
            Act::Turn { .. } => None,
        }
    }

    /// Its cells around the block, in the order the builder fills them. A builder guide leaves out
    /// its own cell and those that touch it (`TileEntityBuilderGuide#canAddCoord`).
    fn made(&self, stands: Orientation, builder: bool) -> Vec<Cell> {
        let mut cells = Vec::new();
        self.mode
            .generate(&Bounds::from_half_axes(self.neg, self.pos), |cell| {
                if !builder || cell.iter().any(|v| v.abs() > 1) {
                    cells.push(cell);
                }
            });
        // Sorted before it is turned, as in the original.
        let mut cells = unique(cells);
        cells
            .iter_mut()
            .for_each(|cell| *cell = stands.to_world(*cell));
        cells
    }

    /// [`Self::made`], kept while it is in use: the largest has a hundred thousand cells, and a
    /// builder asks at each block it places.
    pub fn cells(&self, stands: Orientation, builder: bool) -> Arc<Vec<Cell>> {
        // The colour makes no other shape.
        let plain = Self {
            colour: WHITE,
            ..*self
        };
        let key = (plain, stands, builder);
        let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = kept.iter().position(|(other, _)| *other == key) {
            let found = kept.remove(at);
            let cells = found.1.clone();
            kept.push(found);
            return cells;
        }
        let cells = Arc::new(self.made(stands, builder));
        if kept.len() >= KEEP {
            kept.remove(0);
        }
        kept.push((key, cells.clone()));
        cells
    }
}

type Kept = Vec<((Guide, Orientation, bool), Arc<Vec<Cell>>)>;

/// The shapes asked for last, the newest at the end.
static KEPT: Mutex<Kept> = Mutex::new(Vec::new());
const KEEP: usize = 16;

/// Whether the shape shows (`shouldRender`), by `guide.redstoneSensitivity`: always at 0, without
/// power below 0, with it above.
pub fn shows(sensitivity: i32, active: bool) -> bool {
    sensitivity == 0 || ((sensitivity < 0) != active)
}

/// Whether the guide notices redstone at all (`updateRedstone`). At 0 it keeps what it knew, so a
/// builder guide placed then never builds.
pub fn listens(sensitivity: i32) -> bool {
    sensitivity != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAP: i32 = 64;

    fn axis(axis: usize, positive: bool) -> HalfAxis {
        HalfAxis { axis, positive }
    }

    fn ball(reach: i32) -> Guide {
        Guide {
            mode: Shape::Sphere,
            ..Guide::read(|_| Some(reach), CAP)
        }
    }

    #[test]
    fn what_is_saved_comes_back() {
        let mut guide = Guide::default();
        guide.set_size([1, 2, 3], [4, 5, 6], CAP).unwrap();
        guide.mode = Shape::Octagon;
        guide.colour = 0x00B3_312C;
        let saved = guide.written();
        let number = |name: &str| saved.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        assert_eq!(Guide::read(number, CAP), guide);
        assert_eq!(number("NegY"), Some(2));
        assert_eq!(number("PosZ"), Some(6));
        assert_eq!(number("Mode"), Some(8));
        assert_eq!(number("Color"), Some(11_743_532));
    }

    #[test]
    fn bad_data_is_cut_or_as_new() {
        assert_eq!(Guide::read(|_| None, CAP), Guide::default());
        let odd = Guide::read(|_| Some(-1), CAP);
        assert_eq!(odd.corners(), [0; 6]);
        assert_eq!((odd.mode, odd.colour), (Shape::Sphere, WHITE));
        let huge = Guide::read(|_| Some(i32::MAX), 3);
        assert_eq!(huge.corners(), [-3, -3, -3, 3, 3, 3]);
        assert_eq!(huge.mode, Shape::Sphere);
    }

    #[test]
    fn a_side_stops_at_nothing_and_at_the_cap() {
        let mut guide = Guide::read(|_| Some(1), 2);
        let up = axis(1, true);
        assert_eq!(guide.press(Act::Step(up, 1), 2), Some(Changed::Size));
        assert_eq!(guide.press(Act::Step(up, 1), 2), None);
        assert_eq!(guide.corners(), [-1, -1, -1, 1, 2, 1]);
        let west = axis(0, false);
        assert_eq!(guide.press(Act::Step(west, -1), 2), Some(Changed::Size));
        assert_eq!(guide.press(Act::Step(west, -1), 2), None);
        assert_eq!(guide.corners(), [0, -1, -1, 1, 2, 1]);
    }

    #[test]
    fn a_copy_goes_to_the_other_side() {
        let mut guide = Guide::default();
        guide.set_size([1, 2, 3], [4, 5, 6], CAP).unwrap();
        assert_eq!(
            guide.press(Act::Copy(axis(1, true)), CAP),
            Some(Changed::Size)
        );
        assert_eq!(
            guide.press(Act::Copy(axis(2, false)), CAP),
            Some(Changed::Size)
        );
        assert_eq!(guide.corners(), [-1, -5, -3, 4, 5, 3]);
    }

    #[test]
    fn each_side_is_checked_by_itself() {
        let mut guide = Guide::default();
        assert_eq!(guide.set_size([0; 3], [0, 65, 0], CAP), Err("PosY"));
        assert_eq!(guide.set_size([0; 3], [0, 0, -1], CAP), Err("PosZ"));
        assert_eq!(guide.set_size([0, -1, 0], [0; 3], CAP), Err("NegY"));
        assert_eq!(guide, Guide::default());
    }

    #[test]
    fn the_shapes_go_round() {
        let mut guide = Guide::default();
        assert_eq!(guide.press(Act::Mode(-1), CAP), Some(Changed::Mode));
        assert_eq!(guide.mode, Shape::Planes);
        for (at, (shape, _)) in SHAPES.iter().enumerate() {
            guide.press(Act::Mode(1), CAP);
            assert_eq!(guide.mode, *shape);
            assert_eq!(shape.number(), at as i32);
        }
        assert_eq!(Shape::FullCuboid.key(), "openblocks.misc.shape.full_cuboid");
    }

    #[test]
    fn redstone_decides_what_shows() {
        let shown = |sensitivity| [false, true].map(|active| shows(sensitivity, active));
        assert_eq!(shown(1), [false, true]);
        assert_eq!(shown(0), [true, true]);
        assert_eq!(shown(-1), [true, false]);
        assert!(listens(1) && listens(-1) && !listens(0));
    }

    #[test]
    fn a_builder_leaves_out_its_middle() {
        let mut guide = Guide::read(|_| Some(1), CAP);
        guide.mode = Shape::FullCuboid;
        let stands = Orientation::default();
        assert_eq!(guide.cells(stands, false).len(), 26);
        assert!(guide.cells(stands, true).is_empty());
        let ball = ball(2);
        assert_eq!(ball.cells(stands, true).len(), 54);
        assert!(ball
            .cells(stands, true)
            .iter()
            .all(|c| c.iter().any(|v| v.abs() == 2)));
    }

    #[test]
    fn the_lowest_layer_comes_first_and_the_shape_turns_with_the_block() {
        let ball = ball(2);
        let cells = ball.cells(Orientation::default(), true);
        assert!(cells.is_sorted_by_key(|c| c[1]));
        assert_eq!(cells[0][1], -2);
        // A dome's flat side looks north, and down once its top does.
        let dome = Guide {
            mode: Shape::Dome,
            ..ball
        };
        let north = dome.cells(Orientation::of("north", "0"), false);
        assert!(north.iter().all(|c| c[1] >= 0));
    }
}
