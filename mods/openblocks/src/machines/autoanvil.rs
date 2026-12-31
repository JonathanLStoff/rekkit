use crate::xp::liquid_xp::level_to_liquid;

pub const TOOL: usize = 0;
pub const MODIFIER: usize = 1;
pub const OUTPUT: usize = 2;
pub const SLOTS: usize = 3;
pub const DRINKS: u32 = 100;
pub const REST: i32 = 40;

pub const AUTO_TOOL: usize = 0;
pub const AUTO_MODIFIER: usize = 1;
pub const AUTO_OUTPUT: usize = 2;
pub const AUTO_XP: usize = 3;

pub fn capacity(ratio: i32) -> u32 {
    level_to_liquid(45, ratio)
}

pub fn count(counter: i32, output_empty: bool) -> (i32, bool) {
    if counter < 0 && output_empty {
        (REST, true)
    } else {
        (counter.clamp(0, REST + 1) - 1, false)
    }
}

pub fn left(held: u32, used: u32) -> u32 {
    match used {
        0 => 0,
        _ => held.saturating_sub(used),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticks(mut counter: i32) -> i32 {
        for tick in 1.. {
            let (now, tries) = count(counter, true);
            if tries {
                assert_eq!(now, REST);
                return tick;
            }
            counter = now;
        }
        unreachable!()
    }

    #[test]
    fn it_tries_every_forty_two_ticks() {
        assert_eq!(ticks(REST), 42);
        assert_eq!(ticks(0), 2);
    }

    #[test]
    fn a_full_output_holds_the_try_back_until_it_is_empty() {
        let mut counter = REST;
        for _ in 0..500 {
            let (now, tries) = count(counter, false);
            assert!(!tries);
            counter = now;
        }
        assert_eq!(counter, -1);
        assert_eq!(count(counter, true), (REST, true));
    }

    #[test]
    fn odd_saved_counters_do_no_harm() {
        assert_eq!(count(i32::MIN, false), (-1, false));
        assert_eq!(count(i32::MAX, true), (REST, false));
    }

    #[test]
    fn the_tank_holds_level_forty_five() {
        assert_eq!(capacity(20), 49_800);
    }

    #[test]
    fn work_without_a_number_takes_the_whole_stack() {
        assert_eq!(left(64, 3), 61);
        assert_eq!(left(2, 3), 0);
        assert_eq!(left(1, 0), 0);
    }
}
