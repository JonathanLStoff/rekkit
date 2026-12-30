//! What an imaginary block keeps (`TileEntityImaginary` with its `PanelData` and `StairsData`), under
//! the original's names. Bad data is bounded: the original crashed on an unknown `Type`.

use super::rule::Drawing;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Block,
    Panel,
    HalfPanel,
    Stairs,
}

impl Shape {
    pub fn name(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Panel => "panel",
            Self::HalfPanel => "half_panel",
            Self::Stairs => "stairs",
        }
    }

    pub fn of(name: &str) -> Self {
        [Self::Panel, Self::HalfPanel, Self::Stairs]
            .into_iter()
            .find(|shape| shape.name() == name)
            .unwrap_or_default()
    }
}

/// The four ways stairs go up, by their `Orientation` (`ForgeDirection.ordinal`).
const ORIENTATIONS: [(&str, i8); 4] = [("north", 2), ("south", 3), ("west", 4), ("east", 5)];

/// The way a player looks, which is the way their stairs go up (`BlockUtils.get2dOrientation`).
pub fn facing(yaw: f32) -> &'static str {
    let quarter = (f64::from(yaw * 4.0 / 360.0) + 0.5).floor() as i32;
    ["south", "west", "north", "east"][(quarter & 3) as usize]
}

/// The fields as they are saved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Saved {
    pub colour: Option<i32>,
    pub inverted: bool,
    pub kind: i8,
    pub panel: f32,
    pub lower: f32,
    pub upper: f32,
    pub orientation: i8,
}

/// The one height of a half panel, and of the lower half of stairs.
const HALF: f32 = 0.5;
const FULL: f32 = 1.0;

impl Saved {
    /// The fields of a block with this state.
    pub fn new(drawing: Drawing, shape: Shape, facing: &str) -> Self {
        let empty = Self {
            colour: drawing.colour,
            inverted: drawing.inverted,
            ..Self::default()
        };
        match shape {
            Shape::Block => empty,
            Shape::Panel | Shape::HalfPanel => Self {
                kind: 1,
                panel: if shape == Shape::Panel { FULL } else { HALF },
                ..empty
            },
            Shape::Stairs => Self {
                kind: 2,
                lower: HALF,
                upper: FULL,
                orientation: ORIENTATIONS
                    .iter()
                    .find(|(name, _)| *name == facing)
                    .map_or(2, |&(_, number)| number),
                ..empty
            },
        }
    }

    pub fn drawing(self) -> Drawing {
        Drawing {
            colour: self.colour,
            inverted: self.inverted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stairs_go_up_where_the_player_looks() {
        for (yaw, side) in [
            (0.0, "south"),
            (44.0, "south"),
            (45.0, "west"),
            (90.0, "west"),
            (180.0, "north"),
            (-180.0, "north"),
            (-90.0, "east"),
            (270.0, "east"),
            (-45.0, "south"),
        ] {
            assert_eq!(facing(yaw), side, "{yaw}");
        }
    }

    #[test]
    fn each_shape_has_its_fields() {
        let pencil = Drawing::default();
        let of = |shape| Saved::new(pencil, shape, "south");
        assert_eq!(of(Shape::Block), Saved::default());
        assert_eq!((of(Shape::Panel).kind, of(Shape::Panel).panel), (1, 1.0));
        assert_eq!(of(Shape::HalfPanel).panel, 0.5);
        let stairs = of(Shape::Stairs);
        assert_eq!((stairs.kind, stairs.lower, stairs.upper), (2, 0.5, 1.0));
        assert_eq!(stairs.orientation, 3);
    }

    #[test]
    fn the_drawing_comes_back() {
        let crayon = Drawing {
            colour: Some(7),
            inverted: true,
        };
        assert_eq!(Saved::new(crayon, Shape::Stairs, "").drawing(), crayon);
    }

    #[test]
    fn an_unknown_shape_is_a_block() {
        assert_eq!(Shape::of("stairs"), Shape::Stairs);
        assert_eq!(Shape::of("ball"), Shape::Block);
    }
}
