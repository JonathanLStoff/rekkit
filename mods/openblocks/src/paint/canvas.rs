//! What a canvas is made of (`TileEntityCanvas`): the block it covers, a colour for each side and
//! the layers painted over it. Drops and blocks are the caller's to make: every change says what
//! falls off.

use rekkit_core::side::Direction;

use super::covered;
use super::layers::{Laid, Layers, Stencil, WHITE};

pub const CANVAS: &str = "openblocks:canvas";
pub const GLASS: &str = "openblocks:canvasglass";
const AIR: &str = "minecraft:air";

/// Where each side's layers are saved, in the order of the sides.
pub const SIDES: [&str; 6] = [
    "stencilsDown",
    "stencilsUp",
    "stencilsNorth",
    "stencilsSouth",
    "stencilsWest",
    "stencilsEast",
];

pub fn is_canvas(block: &str) -> bool {
    block == CANVAS || block == GLASS
}

/// The canvas a brush or a stencil makes of `block`; None for one that cannot be painted.
pub fn canvas_for(block: &str) -> Option<&'static str> {
    covered::is_paintable(block).then(|| {
        if covered::is_glass(block) {
            GLASS
        } else {
            CANVAS
        }
    })
}

/// Which sides a brush or a squeegee means: all of them for one who sneaks.
pub fn meant(side: Direction, sneaks: bool) -> Vec<Direction> {
    if sneaks {
        Direction::ALL.to_vec()
    } else {
        vec![side]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas {
    covers: Option<String>,
    meta: i32,
    colours: [u32; 6],
    sides: [Layers; 6],
}

impl Default for Canvas {
    fn default() -> Self {
        Self::load(None, 0, [WHITE; 6], Default::default())
    }
}

/// What a click with no tool did to a canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// Nothing lies on the side: the click goes on.
    Passed,
    Turned,
    /// This stencil came off and drops.
    Removed(Stencil),
}

impl Canvas {
    /// One read from its saved data.
    pub fn load(covers: Option<&str>, meta: i32, colours: [u32; 6], sides: [Layers; 6]) -> Self {
        Self {
            covers: covers
                .filter(|block| !block.is_empty() && *block != AIR)
                .map(str::to_owned),
            meta,
            colours: colours.map(|colour| colour & WHITE),
            sides,
        }
    }

    /// `setPaintedBlockBlock`: a new one over `block`.
    pub fn over(block: &str, meta: i32) -> Self {
        Self::load(Some(block), meta, [WHITE; 6], Default::default())
    }

    /// The block it covers.
    pub fn covers(&self) -> Option<&str> {
        self.covers.as_deref()
    }

    /// The covered block as the original saves it: air for none.
    pub fn saved_block(&self) -> &str {
        self.covers().unwrap_or(AIR)
    }

    pub fn meta(&self) -> i32 {
        self.meta
    }

    pub fn colours(&self) -> [u32; 6] {
        self.colours
    }

    pub fn colour(&self, side: Direction) -> u32 {
        self.colours[side as usize]
    }

    pub fn layers(&self, side: Direction) -> &Layers {
        &self.sides[side as usize]
    }

    /// The sprite the covered block has on `side`.
    pub fn face(&self, side: Direction) -> Option<&'static str> {
        covered::face(self.covers()?, self.meta, side)
    }

    /// `applyPaint`. True if it changed anything: a side that has the colour already, or no room for
    /// another layer, does not count.
    pub fn paint(&mut self, colour: u32, sides: &[Direction]) -> bool {
        let mut changed = false;
        for &side in sides {
            let layers = &mut self.sides[side as usize];
            if layers.cover().is_some() {
                changed |= layers.paint_through(colour);
            } else {
                let base = &mut self.colours[side as usize];
                changed |= layers.clear() || *base != colour & WHITE;
                *base = colour & WHITE;
            }
        }
        changed
    }

    /// `removePaint`: the stencils that lay there and drop. Only the top one of a side does, as in
    /// the original: those below are paint by now.
    pub fn clean(&mut self, sides: &[Direction]) -> Vec<(Direction, Stencil)> {
        let mut dropped = Vec::new();
        for &side in sides {
            let layers = &mut self.sides[side as usize];
            dropped.extend(layers.cover().map(|stencil| (side, stencil)));
            layers.clear();
            self.colours[side as usize] = WHITE;
        }
        dropped
    }

    /// The block to put back, and its number, once nothing is painted any more.
    pub fn uncovered(&self) -> Option<(&str, i32)> {
        let clean = self.sides.iter().all(Layers::is_empty) && self.colours == [WHITE; 6];
        clean.then_some((self.covers()?, self.meta))
    }

    /// `useStencil`.
    pub fn lay(&mut self, side: Direction, stencil: Stencil) -> Laid {
        self.sides[side as usize].lay(stencil)
    }

    /// `onBlockActivated`, with nothing in the hand that is used on a canvas.
    pub fn click(&mut self, side: Direction, sneaks: bool) -> Click {
        let layers = &mut self.sides[side as usize];
        if sneaks {
            layers.remove_cover().map_or(Click::Passed, Click::Removed)
        } else if layers.rotate_cover() {
            Click::Turned
        } else {
            Click::Passed
        }
    }

    /// `addDrops`: what drops however it is removed.
    pub fn stencils(&self) -> impl Iterator<Item = Stencil> + '_ {
        self.sides.iter().filter_map(Layers::cover)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::{Down, East, North, South, Up};

    const RED: u32 = 0xFF_0000;
    const BLUE: u32 = 0x00_00FF;

    #[test]
    fn a_brush_colours_the_sides_it_means() {
        let mut canvas = Canvas::default();
        assert!(canvas.paint(BLUE, &meant(North, false)));
        assert_eq!(canvas.colours(), [WHITE, WHITE, BLUE, WHITE, WHITE, WHITE]);
        assert!(!canvas.paint(BLUE, &[North]));
        assert!(canvas.paint(BLUE, &meant(North, true)));
        assert_eq!(canvas.colours(), [BLUE; 6]);
        assert!(!canvas.paint(BLUE, &Direction::ALL));
    }

    #[test]
    fn paint_on_a_stencil_leaves_its_pattern_and_the_other_sides_their_colour() {
        let mut canvas = Canvas::over("minecraft:stone", 0);
        assert_eq!(canvas.lay(North, Stencil::Border), Laid::New);
        assert!(canvas.paint(BLUE, &Direction::ALL));
        assert_eq!(canvas.colours(), [BLUE, BLUE, WHITE, BLUE, BLUE, BLUE]);
        assert_eq!(canvas.layers(North).len(), 2);
        assert!(canvas.layers(South).is_empty());
    }

    #[test]
    fn paint_on_a_side_without_a_stencil_covers_its_layers() {
        let mut canvas = Canvas::default();
        canvas.lay(Up, Stencil::Heart);
        canvas.paint(RED, &[Up]);
        assert_eq!(canvas.click(Up, true), Click::Removed(Stencil::Heart));
        assert_eq!(canvas.layers(Up).len(), 1);
        // The colour below is white already, but the heart goes.
        assert!(canvas.paint(WHITE, &[Up]));
        assert!(canvas.layers(Up).is_empty());
    }

    #[test]
    fn a_click_turns_a_stencil_and_a_sneaking_one_takes_it_off() {
        let mut canvas = Canvas::default();
        assert_eq!(canvas.click(East, false), Click::Passed);
        assert_eq!(canvas.click(East, true), Click::Passed);
        canvas.lay(East, Stencil::Spiral);
        assert_eq!(canvas.click(East, false), Click::Turned);
        assert_eq!(canvas.click(East, true), Click::Removed(Stencil::Spiral));
        assert!(canvas.layers(East).is_empty());
    }

    #[test]
    fn a_squeegee_cleans_and_the_covered_block_comes_back() {
        let mut canvas = Canvas::over("minecraft:oak_log", 4);
        canvas.paint(RED, &[South]);
        canvas.lay(North, Stencil::Border);
        canvas.paint(RED, &[North]);
        assert_eq!(canvas.clean(&[South]), []);
        assert_eq!(canvas.uncovered(), None);
        assert_eq!(canvas.clean(&Direction::ALL), [(North, Stencil::Border)]);
        assert_eq!(canvas.uncovered(), Some(("minecraft:oak_log", 4)));

        let mut plain = Canvas::default();
        plain.paint(RED, &[South]);
        plain.clean(&Direction::ALL);
        assert_eq!(plain.uncovered(), None);
        assert_eq!(plain, Canvas::default());
    }

    #[test]
    fn a_broken_one_drops_the_stencils_that_lie_on_it() {
        let mut canvas = Canvas::default();
        canvas.lay(Down, Stencil::Hole);
        canvas.lay(Up, Stencil::Music);
        canvas.paint(RED, &[Up]);
        canvas.lay(North, Stencil::Balloon);
        canvas.click(North, true);
        let dropped: Vec<_> = canvas.stencils().collect();
        assert_eq!(dropped, [Stencil::Hole, Stencil::Music]);
    }

    #[test]
    fn glass_becomes_a_glass_canvas() {
        assert_eq!(canvas_for("minecraft:glass"), Some(GLASS));
        assert_eq!(canvas_for("minecraft:stone"), Some(CANVAS));
        assert_eq!(canvas_for(CANVAS), None);
        assert_eq!(canvas_for("minecraft:white_wool"), None);
    }

    #[test]
    fn air_and_no_name_cover_nothing() {
        for nothing in [None, Some(""), Some("minecraft:air")] {
            let canvas = Canvas::load(nothing, 3, [WHITE; 6], Default::default());
            assert_eq!(canvas.covers(), None);
            assert_eq!(canvas.saved_block(), "minecraft:air");
            assert_eq!(canvas.face(Up), None);
        }
    }
}
