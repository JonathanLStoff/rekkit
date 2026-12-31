//! The sky block (`BlockSky`): its two bits, and when it is a hole to the sky.

/// The metadata of the original: bit 1 is `inverted`, bit 2 is `powered`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sky {
    pub inverted: bool,
    /// The signal, as its last tick found it.
    pub powered: bool,
}

/// The item's colour from the fog's: `ColorUtils.RGB` cuts each part down to a whole number.
pub fn fog_tint([red, green, blue]: [f32; 3]) -> u32 {
    let part = |value: f32| (value * 255.0) as u32 & 0xFF;
    0xFF00_0000 | part(red) << 16 | part(green) << 8 | part(blue)
}

/// A change of the signal shows this many ticks later.
pub const DELAY: i32 = 1;

impl Sky {
    /// Whether the sky shows through it.
    pub fn active(self) -> bool {
        self.powered != self.inverted
    }

    /// Whether a change beside it, which finds this signal, makes it tick.
    pub fn stirs(self, signal: bool) -> bool {
        self.powered != signal
    }

    /// What its tick makes of it.
    pub fn ticked(self, signal: bool) -> Self {
        Self {
            powered: signal,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signal_opens_the_normal_one_and_closes_the_inverted_one() {
        let normal = Sky::default();
        let inverted = Sky {
            inverted: true,
            ..normal
        };
        assert!(!normal.active() && inverted.active());
        assert!(normal.ticked(true).active() && !inverted.ticked(true).active());
        assert_eq!(inverted.ticked(true).ticked(false), inverted);
    }

    #[test]
    fn the_item_has_the_fogs_colour() {
        assert_eq!(fog_tint([0.0; 3]), 0xFF00_0000);
        assert_eq!(fog_tint([1.0, 0.5, 0.2]), 0xFFFF_7F33);
    }

    #[test]
    fn only_a_new_signal_makes_it_tick() {
        let powered = Sky::default().ticked(true);
        assert!(powered.stirs(false) && !powered.stirs(true));
        assert!(Sky::default().stirs(true) && !Sky::default().stirs(false));
    }
}
