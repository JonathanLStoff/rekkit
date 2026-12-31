//! The luggage's colours (`EntityLuggageRenderer`).

pub const PLAIN: &str = "openblocks:models/luggage";
pub const SPECIAL: &str = "openblocks:models/luggage_special";
/// The charge over a special one that has an owner: the game's, by its name in our atlas file.
pub const CHARGE: &str = "openblocks:mob/creeper_armor";
/// Its colour: half grey, added to what is behind.
pub const CHARGE_COLOUR: u32 = 0xFF80_8080;
/// The age at which the item's mob is drawn.
const ITEM_AGE: f32 = 0.5;

/// 0xRRGGBB for a luggage `age` ticks old.
pub fn tint(special: bool, age: f32) -> u32 {
    if !special {
        return 0xFF_FFFF;
    }
    let swing = (f64::from(age) * 0.05).sin().abs() as f32;
    let part = ((swing * 0.4 + 0.6) * 255.0).round() as u32;
    part << 16 | part << 8 | 0xFF
}

/// The item's colour never changes: the mob drawn for it never gets older.
pub fn item_tint(special: bool) -> u32 {
    tint(special, ITEM_AGE)
}

/// How far the charge has moved over the sheet, both ways. Whole turns change nothing.
pub fn charge_offset(age: f32) -> f32 {
    (age * 0.01).fract()
}

/// Blocks walked, times 0.6, that make a step.
const STRIDE: f64 = 0.6;

/// What the feet have walked, and where the next step is due.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steps {
    walked: f64,
    next: f64,
}

impl Steps {
    /// Adds a tick's way along the ground; true when a step is heard.
    pub fn walk(&mut self, [x, z]: [f64; 2], on_ground: bool) -> bool {
        self.walked += x.hypot(z) * STRIDE;
        if !on_ground || self.walked <= self.next {
            return false;
        }
        self.next = self.walked.floor() + 1.0;
        true
    }
}

pub const STEP: &str = "openblocks:luggage.walk";
pub const STEP_VOLUME: f32 = 0.3;

pub fn step_pitch(roll: f32) -> f32 {
    0.7 + roll * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_special_one_is_blue() {
        assert_eq!(tint(false, 30.0), 0xFF_FFFF);
        assert_eq!(tint(true, 0.0), 0x99_99FF);
        assert_eq!(tint(true, 10.0 * std::f32::consts::PI), 0xFF_FFFF);
        assert_eq!(item_tint(true), 0x9C_9CFF);
    }

    #[test]
    fn a_step_every_block_and_two_thirds() {
        let mut steps = Steps::default();
        let heard = (0..100).filter(|_| steps.walk([0.1, 0.0], true)).count();
        assert_eq!(heard, 6);
        assert!(!steps.walk([5.0, 0.0], false));
        assert!(steps.walk([0.0, 0.0], true));
    }
}
