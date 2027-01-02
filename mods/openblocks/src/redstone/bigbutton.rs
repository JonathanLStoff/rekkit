pub fn hold_ticks(count: Option<i32>) -> i32 {
    count.unwrap_or(1).max(1)
}

pub fn count_down(left: i32) -> Option<i32> {
    (left > 0).then(|| left - 1)
}

pub fn signal(active: bool, direct: bool, at_wall: bool) -> i32 {
    if active && (at_wall || !direct) {
        15
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_lasts_the_stack_and_at_least_a_tick() {
        assert_eq!(hold_ticks(None), 1);
        assert_eq!(hold_ticks(Some(0)), 1);
        assert_eq!(hold_ticks(Some(8)), 8);
        assert_eq!(hold_ticks(Some(64)), 64);
    }

    #[test]
    fn comes_up_after_its_ticks() {
        let mut left = 3;
        let mut ticks = 0;
        while let Some(next) = count_down(left) {
            left = next;
            ticks += 1;
        }
        assert_eq!(ticks, 3);
        assert_eq!(count_down(0), None);
        assert_eq!(count_down(-5), None);
    }

    #[test]
    fn powers_every_side_but_only_its_wall_through_a_block() {
        assert_eq!(signal(true, false, false), 15);
        assert_eq!(signal(true, false, true), 15);
        assert_eq!(signal(true, true, true), 15);
        assert_eq!(signal(true, true, false), 0);
        assert_eq!(signal(false, true, true), 0);
        assert_eq!(signal(false, false, false), 0);
    }
}
