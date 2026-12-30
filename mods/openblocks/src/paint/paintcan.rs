//! The paint can (`TileEntityPaintCan`, `ItemPaintCan`): a colour and how often a brush can still be
//! dipped in it.

use super::layers::WHITE;

/// A full can.
pub const FULL: i32 = 30;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Paint {
    /// 0xRRGGBB. A can nobody filled is black.
    pub colour: u32,
    pub amount: i32,
}

/// What a click does to a standing can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dip {
    Nothing,
    /// The brush takes the colour, and this is left.
    Painted(Paint),
    /// It is empty: a bucket drops and the can is gone. The brush that took the last paint has it.
    Empty {
        painted: bool,
    },
}

impl Paint {
    pub fn new(colour: u32, amount: i32) -> Self {
        Self {
            colour: colour & WHITE,
            amount,
        }
    }

    pub fn full(colour: u32) -> Self {
        Self::new(colour, FULL)
    }

    /// `ItemPaintCan.getDamage`, between none and all of its durability.
    pub fn damage(self) -> u32 {
        (FULL - self.amount).clamp(0, FULL).unsigned_abs()
    }

    /// `onBlockActivated`: the check for an empty can comes after the dip, in the same click.
    pub fn clicked(self, with_brush: bool) -> Dip {
        let painted = with_brush && self.amount > 0;
        let left = Self {
            amount: self.amount - i32::from(painted),
            ..self
        };
        if left.amount <= 0 {
            Dip::Empty { painted }
        } else if painted {
            Dip::Painted(left)
        } else {
            Dip::Nothing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brush_takes_one_of_what_is_left() {
        let can = Paint::full(0xFF_0000);
        assert_eq!(can.clicked(true), Dip::Painted(Paint::new(0xFF_0000, 29)));
        assert_eq!(can.clicked(false), Dip::Nothing);
    }

    #[test]
    fn the_last_dip_leaves_a_bucket() {
        let can = Paint::new(5, 1);
        assert_eq!(can.clicked(true), Dip::Empty { painted: true });
        assert_eq!(can.clicked(false), Dip::Nothing);
        for with_brush in [true, false] {
            let empty = Paint::default().clicked(with_brush);
            assert_eq!(empty, Dip::Empty { painted: false });
        }
    }

    #[test]
    fn its_damage_shows_what_is_gone() {
        let damages = [30, 12, 0, 99, -4].map(|amount| Paint::new(0, amount).damage());
        assert_eq!(damages, [0, 18, 30, 0, 30]);
    }
}
