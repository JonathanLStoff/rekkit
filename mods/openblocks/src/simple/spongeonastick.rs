//! The sponge on a stick (`ItemSpongeOnAStick`): what soaking does to it.

use super::sponge::{Liquid, soak_until};

/// How long lava burns who holds the stick, in ticks.
pub const BURNS: i32 = 6 * 20;

/// The stick after a use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Used {
    /// None when the stick is gone.
    pub damage: Option<i32>,
    pub burnt: bool,
}

/// Uses a stick with `damage` of `limit` on the cube around `centre`; `take` as in `sponge::soak`.
/// One damage a cell. In its last use a stick may take more cells than it has uses left.
pub fn soak(
    centre: [i32; 3],
    range: i32,
    damage: i32,
    limit: i32,
    mut take: impl FnMut([i32; 3]) -> Option<Liquid>,
) -> Used {
    let worn = std::cell::Cell::new(damage);
    let burnt = soak_until(
        centre,
        range,
        |cell| {
            let taken = take(cell)?;
            worn.set(worn.get().saturating_add(1));
            Some(taken)
        },
        || worn.get() >= limit,
    );
    let damage = Some(worn.get()).filter(|&damage| !burnt && damage < limit);
    Used { damage, burnt }
}

/// The cell a use in the air is centred on: the original cuts the fraction off, so west and north
/// of the world's middle it is the cell beside the player's.
pub fn cell(feet: [f64; 3]) -> [i32; 3] {
    feet.map(|at| at as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn used(damage: i32, limit: i32, liquid: impl Fn([i32; 3]) -> Option<Liquid>) -> (Used, usize) {
        let mut taken = 0;
        let used = soak([0; 3], 3, damage, limit, |cell| {
            let found = liquid(cell);
            taken += usize::from(found.is_some());
            found
        });
        (used, taken)
    }

    #[test]
    fn each_cell_costs_one() {
        let three = |[x, y, z]: [i32; 3]| (y == 0 && z == 0 && x > 0).then_some(Liquid::Other);
        let kept = |damage| Used {
            damage: Some(damage),
            burnt: false,
        };
        assert_eq!(used(0, 256, three), (kept(3), 3));
        assert_eq!(used(7, 256, |_| None), (kept(7), 0));
    }

    #[test]
    fn goes_at_the_limit() {
        let gone = Used {
            damage: None,
            burnt: false,
        };
        let one = |cell| (cell == [0; 3]).then_some(Liquid::Other);
        assert_eq!(used(255, 256, one), (gone, 1));
        assert_eq!(used(9, 5, |_| None), (gone, 0));
    }

    #[test]
    fn past_the_limit_it_still_takes_one_cell_of_each_column() {
        let (stick, taken) = used(0, 1, |_| Some(Liquid::Other));
        assert_eq!(stick.damage, None);
        assert_eq!(taken, 49);
    }

    #[test]
    fn lava_burns_it() {
        let one = |cell| (cell == [0; 3]).then_some(Liquid::Lava);
        let burnt = Used {
            damage: None,
            burnt: true,
        };
        assert_eq!(used(0, 256, one), (burnt, 1));
    }

    #[test]
    fn the_cell_is_cut_towards_the_middle() {
        assert_eq!(cell([1.5, 64.0, -1.5]), [1, 64, -1]);
    }
}
