//! Ender pearls charge a golden eye (`GoldenEyeRechargeRecipe`).

/// The damage a pearl takes away.
const PEARL: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// An eye with this damage.
    Eye(u32),
    Pearl,
    Other,
}

/// The damage left when these are crafted together, or None when they are not. No pearl may be
/// wasted. The original takes several eyes and gives back one: that is refused.
pub fn recharge(cells: impl IntoIterator<Item = Cell>) -> Option<u32> {
    let mut eye = None;
    let mut pearls = 0;
    for cell in cells {
        match cell {
            Cell::Eye(damage) if eye.is_none() => eye = Some(damage),
            Cell::Pearl => pearls += 1,
            Cell::Eye(_) | Cell::Other => return None,
        }
    }
    if pearls == 0 {
        return None;
    }
    eye?.checked_sub(pearls * PEARL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Cell::*;

    #[test]
    fn each_pearl_takes_ten() {
        assert_eq!(recharge([Eye(100), Pearl]), Some(90));
        assert_eq!(recharge([Pearl, Eye(100), Pearl]), Some(80));
        assert_eq!(recharge([Pearl, Pearl, Pearl, Eye(30)]), Some(0));
        assert_eq!(recharge([Eye(15), Pearl]), Some(5));
    }

    #[test]
    fn no_pearl_is_wasted_and_no_eye_lost() {
        for cells in [
            &[Eye(15), Pearl, Pearl][..],
            &[Eye(9), Pearl],
            &[Eye(0), Pearl],
            &[Eye(100)],
            &[Pearl, Pearl],
            &[Eye(100), Eye(100), Pearl],
            &[Eye(100), Pearl, Other],
            &[],
        ] {
            assert_eq!(recharge(cells.iter().copied()), None, "{cells:?}");
        }
    }
}
