//! How the magnet follows (`EntitySmoothMove.MoveSmoother`, the cartographer's too), and the line
//! it hangs on (`CraneRegistry.Data`).

pub use crate::maps::cartographer::{near, Smoother, Step, CLIENT, SERVER};

const SHORTEST: f64 = 0.25;
const LONGEST: f64 = 10.0;
/// In a tick.
const SPEED: f64 = 0.1;

/// The line of one player. Never saved: who comes back begins with a new one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub length: f64,
    pub extending: bool,
}

impl Default for Line {
    fn default() -> Self {
        Self {
            length: SHORTEST,
            extending: false,
        }
    }
}

impl Line {
    /// The press of the control: which way the line goes while the button is held. `by_sneaking`
    /// is the setting `crane.boringMode`; without it every press turns the way round.
    pub fn press(&mut self, by_sneaking: bool, sneaks: bool) {
        self.extending = if by_sneaking { sneaks } else { !self.extending };
    }

    /// A tick with the button held. The original's last step goes to 10.05.
    pub fn moves(&mut self) {
        let by = if self.extending { SPEED } else { -SPEED };
        self.length = (self.length + by).clamp(SHORTEST, LONGEST);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_by_half_of_at_most_five_blocks_and_jumps_when_there_or_lost() {
        let zero = [0.0; 3];
        assert_eq!(
            SERVER.step(zero, [4.0, 0.0, 0.0]),
            Step::Move([2.0, 0.0, 0.0])
        );
        assert_eq!(
            SERVER.step(zero, [0.0, 100.0, 0.0]),
            Step::Move([0.0, 2.5, 0.0])
        );
        assert_eq!(
            CLIENT.step(zero, [0.0, 0.0, -4.0]),
            Step::Move([0.0, 0.0, -0.25])
        );
        assert_eq!(SERVER.step(zero, [0.009, 0.0, 0.0]), Step::Jump);
        assert_eq!(SERVER.step(zero, [128.1, 0.0, 0.0]), Step::Jump);
        assert_eq!(CLIENT.step(zero, [8.1, 0.0, 0.0]), Step::Jump);
    }

    #[test]
    fn the_line_goes_from_a_quarter_to_ten_blocks_and_back_in_98_ticks() {
        let mut line = Line::default();
        assert_eq!((line.length, line.extending), (0.25, false));
        line.moves();
        assert_eq!(line.length, 0.25);
        line.press(true, true);
        for tick in 1..=97 {
            line.moves();
            assert!((line.length - 0.25 - 0.1 * f64::from(tick)).abs() < 1e-9);
        }
        line.moves();
        assert_eq!(line.length, 10.0);
        line.moves();
        assert_eq!(line.length, 10.0);
        line.press(true, false);
        for _ in 0..97 {
            line.moves();
            assert!(line.length > 0.25);
        }
        line.moves();
        assert_eq!(line.length, 0.25);
    }

    #[test]
    fn a_press_takes_the_way_from_sneaking_or_turns_it_round() {
        let mut line = Line::default();
        let ways = [(true, true), (true, true), (true, false)].map(|(by, sneaks)| {
            line.press(by, sneaks);
            line.extending
        });
        assert_eq!(ways, [true, true, false]);
        let ways = [true, false, false].map(|sneaks| {
            line.press(false, sneaks);
            line.extending
        });
        assert_eq!(ways, [true, false, true]);
    }
}
