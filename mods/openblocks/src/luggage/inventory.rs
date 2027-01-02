pub const NORMAL: usize = 27;
pub const SPECIAL: usize = 54;

pub const fn size(special: bool) -> usize {
    if special {
        SPECIAL
    } else {
        NORMAL
    }
}

pub fn is_special(shiny: bool, size: i64, last_slot: Option<usize>) -> bool {
    shiny || size > NORMAL as i64 || last_slot.is_some_and(|slot| slot >= NORMAL)
}

pub fn room(held: u32, most: u32) -> u32 {
    most.saturating_sub(held)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_than_27_slots_make_it_special() {
        assert!(!is_special(false, 27, Some(26)));
        assert!(is_special(false, 54, None) && is_special(false, 28, None));
        assert!(is_special(true, 0, None));
        assert!(is_special(false, 27, Some(27)));
        assert!(!is_special(false, -5, None));
        assert_eq!((size(false), size(true)), (27, 54));
    }

    #[test]
    fn an_overfull_slot_takes_nothing() {
        assert_eq!(room(60, 64), 4);
        assert_eq!(room(65, 64), 0);
    }
}
