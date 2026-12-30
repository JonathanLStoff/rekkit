//! The flag (`BlockFlag`, `TileEntityFlag`, `ItemFlagBlock`): its colours, how it stands and turns,
//! and what is drawn of it.

/// A flag's colour by the original's number: the item's kind, saved as `colorIndex`. They are not
/// the game's sixteen dye colours.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Colour(u8);

const COLOURS: [u32; 16] = [
    0x0014_C600,
    0x0029_329C,
    0x00DD_0000,
    0x00FF_AEC9,
    0x00B9_7A57,
    0x00B5_E61D,
    0x0000_A2E8,
    0x0080_0040,
    0x00FF_F200,
    0x00FF_7F27,
    0x00FF_2D2D,
    0x00FF_1797,
    0x00C3_C3C3,
    0x00A3_49A4,
    0x0000_0000,
    0x00FF_FFFF,
];

impl Colour {
    /// More than 15 starts again from the first.
    pub fn of(number: u32) -> Self {
        Self((number & 15) as u8)
    }

    pub fn number(self) -> u8 {
        self.0
    }

    /// The colour a click in the air gives the item.
    pub fn next(self) -> Self {
        Self((self.0 + 1) % 16)
    }

    /// 0xRRGGBB.
    pub fn rgb(self) -> u32 {
        COLOURS[usize::from(self.0)]
    }
}

/// Degrees a click turns a standing flag by.
pub const TURN: f32 = 10.0;

/// What is under or behind a flag, for it to hold on to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// The side turned to the flag is a whole one.
    Solid,
    /// A wooden fence: the original's only one.
    Fence,
    /// Another flag, by the way it faces.
    Flag {
        standing: bool,
    },
    Nothing,
}

/// Whether a flag that faces `facing` stays on what it leans on (`checkBlock`).
pub fn holds(facing: &str, on: Hold) -> bool {
    match (facing, on) {
        // It never hangs from a ceiling.
        ("down", _) => false,
        (_, Hold::Solid) => true,
        ("up", Hold::Fence | Hold::Flag { standing: true }) => true,
        _ => false,
    }
}

/// The angle of a flag placed on the side `facing` of a block: the turn of that side, not the
/// player's.
pub fn placed_angle(facing: &str) -> f32 {
    match facing {
        "north" => -180.0,
        "up" | "west" => 90.0,
        "east" => -90.0,
        _ => 0.0,
    }
}

/// What a click with an empty or a full hand does to it (`TileEntityFlag.onBlockActivated`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// Turns it, and the item in the hand still acts on it.
    Turns,
    /// Nothing, and no item acts.
    Spent,
}

pub fn clicked(facing: &str, sneaking: bool) -> Click {
    if facing == "up" && !sneaking {
        Click::Turns
    } else {
        Click::Spent
    }
}

/// The saved angle; a broken one counts as none.
pub fn angle(saved: f32) -> f32 {
    if saved.is_finite() {
        saved
    } else {
        0.0
    }
}

/// How a flag on a wall leans, after its turn: degrees about x, then a step.
pub const LEAN: (f32, [f32; 3]) = (45.0, [0.0, -0.2, -0.7]);

/// The pole: low corner and size in pixels, on its own texture of this size.
pub const POLE: ([f32; 3], [f32; 3], f32) = ([-0.5, 0.0, -0.5], [1.0, 16.0, 1.0], 32.0);

/// The cloth's two sides, a hair apart, from the top left against the clock as seen from the
/// front, and `[left, top, right, bottom]` of its texture. It hangs along the pole to the south.
pub const CLOTH: [([[f32; 3]; 4], [f32; 4]); 2] = [
    (
        [
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
        [0.0, 0.0, 16.0, 16.0],
    ),
    (
        [
            [0.001, 1.0, 1.0],
            [0.001, 0.0, 1.0],
            [0.001, 0.0, 0.0],
            [0.001, 1.0, 0.0],
        ],
        [16.0, 0.0, 0.0, 16.0],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_go_round() {
        assert_eq!(Colour::default().rgb(), 20 << 16 | 198 << 8);
        assert_eq!(Colour::of(5).rgb(), 181 << 16 | 230 << 8 | 29);
        assert_eq!(Colour::of(15).next(), Colour::of(0));
        assert_eq!(Colour::of(16), Colour::of(0));
        let round = (0..16).fold(Colour::of(3), |colour, _| colour.next());
        assert_eq!(round.number(), 3);
    }

    #[test]
    fn only_a_standing_one_stays_on_a_fence_or_a_flag() {
        let standing = Hold::Flag { standing: true };
        assert!(holds("up", Hold::Fence) && holds("up", standing) && holds("up", Hold::Solid));
        assert!(!holds("up", Hold::Flag { standing: false }) && !holds("up", Hold::Nothing));
        assert!(holds("west", Hold::Solid));
        assert!(!holds("west", Hold::Fence) && !holds("west", standing));
        assert!(!holds("down", Hold::Solid));
    }

    #[test]
    fn a_placed_one_takes_the_turn_of_its_side() {
        let sides = ["up", "north", "south", "west", "east"];
        assert_eq!(sides.map(placed_angle), [90.0, -180.0, 0.0, 90.0, -90.0]);
    }

    #[test]
    fn a_click_turns_only_a_standing_one() {
        assert_eq!(clicked("up", false), Click::Turns);
        assert_eq!(clicked("up", true), Click::Spent);
        assert_eq!(clicked("north", false), Click::Spent);
        assert_eq!(angle(f32::NAN), 0.0);
    }
}
