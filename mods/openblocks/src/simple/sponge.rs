//! What a sponge soaks up (`BlockSponge`), the block's and the one on a stick.

/// The farthest a sponge reaches, whatever the setting says: the original froze the game on a huge
/// one, and a sponge looks at its whole cube whenever a block beside it changes.
pub const MOST_RANGE: i32 = 16;

const DELAY: i32 = 100;

/// How many different waits there are, from `DELAY` up.
pub const DELAYS: i32 = 5;

/// How many puffs of smoke rise from a sponge that lava sets on fire.
pub const SMOKE: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liquid {
    Lava,
    Other,
}

/// How far a sponge reaches with `range` in the settings; below 0 it does not even reach itself.
pub fn reach(range: i32) -> i32 {
    range.clamp(-1, MOST_RANGE)
}

/// Takes the liquid out of every cell of the cube of `range` around `centre`. `take` empties a cell
/// and says what was in it. Returns whether lava was among it.
pub fn soak(centre: [i32; 3], range: i32, take: impl FnMut([i32; 3]) -> Option<Liquid>) -> bool {
    soak_until(centre, range, take, || false)
}

/// The same, but once `full` says so after a cell with liquid, the rest of that column (along z) is
/// left out. The next column goes on, as in the original, whose `break` leaves one loop of three.
pub(super) fn soak_until(
    [x, y, z]: [i32; 3],
    range: i32,
    mut take: impl FnMut([i32; 3]) -> Option<Liquid>,
    mut full: impl FnMut() -> bool,
) -> bool {
    let range = reach(range);
    let mut lava = false;
    for dx in -range..=range {
        for dy in -range..=range {
            for dz in -range..=range {
                if let Some(liquid) = take([x + dx, y + dy, z + dz]) {
                    lava |= liquid == Liquid::Lava;
                    if full() {
                        break;
                    }
                }
            }
        }
    }
    lava
}

/// The ticks to a sponge's next look. `drawn` is below `DELAYS`.
pub fn wait(drawn: i32) -> i32 {
    DELAY + drawn
}

/// Where a puff of smoke starts over the sponge at `pos`; `rolls` are from 0 to below 1. All of them
/// rise over its western edge, as in the original.
pub fn puff(pos: [i32; 3], rolls: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = pos.map(f64::from);
    [x + rolls[0] * 0.1, y + 1.0 + rolls[1], z + rolls[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_at_the_whole_cube_and_no_farther() {
        let mut cells = Vec::new();
        let lava = soak([10, 20, 30], 3, |cell| {
            cells.push(cell);
            None
        });
        assert!(!lava);
        assert_eq!(cells.len(), 343);
        assert_eq!(cells[0], [7, 17, 27]);
        assert_eq!(cells[342], [13, 23, 33]);
    }

    #[test]
    fn a_huge_range_is_cut_and_a_negative_one_reaches_nothing() {
        assert_eq!(reach(i32::MAX), MOST_RANGE);
        assert_eq!(reach(3), 3);
        soak([0; 3], -1, |_| panic!("looked"));
        soak([0; 3], i32::MIN, |_| panic!("looked"));
    }

    #[test]
    fn tells_lava_from_other_liquids() {
        assert!(!soak([0; 3], 1, |_| Some(Liquid::Other)));
        let one = |cell| (cell == [1, 0, 0]).then_some(Liquid::Lava);
        assert!(soak([0; 3], 1, one));
    }

    #[test]
    fn waits_a_hundred_ticks_and_up_to_four_more() {
        assert_eq!(wait(0), 100);
        assert_eq!(wait(DELAYS - 1), 104);
    }

    #[test]
    fn smoke_rises_over_the_block() {
        assert_eq!(puff([1, 2, 3], [0.0; 3]), [1.0, 3.0, 3.0]);
        assert_eq!(puff([1, 2, 3], [0.5; 3]), [1.05, 3.5, 3.5]);
    }
}
