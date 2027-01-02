pub const MOST_RANGE: i32 = 16;

const DELAY: i32 = 100;

pub const DELAYS: i32 = 5;

pub const SMOKE: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liquid {
    Lava,
    Other,
}

pub fn reach(range: i32) -> i32 {
    range.clamp(-1, MOST_RANGE)
}

pub fn soak(centre: [i32; 3], range: i32, take: impl FnMut([i32; 3]) -> Option<Liquid>) -> bool {
    soak_until(centre, range, take, || false)
}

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

pub fn wait(drawn: i32) -> i32 {
    DELAY + drawn
}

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
