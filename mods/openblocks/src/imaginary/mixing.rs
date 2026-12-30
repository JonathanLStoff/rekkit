//! Crayons mixed in the grid (`CrayonMixingRecipe`).

use super::colours::{channels, from_channels};

/// What one filled cell of the grid holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Crayon {
        colour: i32,
        uses: f32,
    },
    /// A pencil, or anything else.
    Other,
}

/// Colour and uses of the crayon the filled cells make. One with less than a use left may lie in the
/// grid, but gives nothing.
pub fn mix(cells: impl IntoIterator<Item = Cell>) -> Option<(i32, f32)> {
    let mut count = 0;
    let mut sums = [0; 3];
    for cell in cells {
        let Cell::Crayon { colour, uses } = cell else {
            return None;
        };
        if uses >= 1.0 {
            count += 1;
            for (sum, channel) in sums.iter_mut().zip(channels(colour)) {
                *sum += channel;
            }
        }
    }
    if count < 2 {
        return None;
    }
    let colour = from_channels(sums.map(|sum| sum / count));
    Some((colour, count as f32 * 0.9))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crayon(colour: i32) -> Cell {
        Cell::Crayon { colour, uses: 10.0 }
    }

    #[test]
    fn the_colour_is_the_average() {
        assert_eq!(
            mix([crayon(0xFF_00_00), crayon(0x00_00_FF)]),
            Some((0x7F_00_7F, 1.8))
        );
        assert_eq!(
            mix([crayon(0x01_02_03), crayon(0x01_02_03), crayon(0x03_03_03)]),
            Some((0x01_02_03, 3.0 * 0.9))
        );
    }

    #[test]
    fn nine_at_most_and_two_at_least() {
        assert_eq!(mix([crayon(5); 9]), Some((5, 9.0 * 0.9)));
        assert_eq!(mix([crayon(5)]), None);
        assert_eq!(mix([]), None);
    }

    #[test]
    fn nothing_else_may_lie_in_the_grid() {
        assert_eq!(mix([crayon(5), crayon(5), Cell::Other]), None);
    }

    #[test]
    fn a_used_up_one_does_not_count() {
        let stub = Cell::Crayon {
            colour: 0xFF_FF_FF,
            uses: 0.75,
        };
        assert_eq!(mix([crayon(5), crayon(5), stub]), Some((5, 1.8)));
        assert_eq!(mix([crayon(5), stub]), None);
    }
}
