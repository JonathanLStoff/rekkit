use crate::xp::liquid_xp::{xp_to_liquid, XP_PER_BOTTLE};

pub const INPUT: usize = 0;
pub const OUTPUT: usize = 1;
pub const SLOTS: usize = 2;
pub const DRINKS: u32 = 10;
pub const WORK: i32 = 40;

pub const AUTO_INPUT: usize = 0;
pub const AUTO_OUTPUT: usize = 1;
pub const AUTO_XP: usize = 2;

pub fn capacity(ratio: i32) -> u32 {
    xp_to_liquid(XP_PER_BOTTLE, ratio)
}

pub fn work(progress: i32, can_work: bool) -> (i32, bool) {
    match progress {
        _ if !can_work => (0, false),
        WORK.. => (0, true),
        _ => (progress.max(0) + 1, false),
    }
}

pub fn sprites(facing: &str) -> [&'static str; 6] {
    const FRONT: &str = "openblocks:block/xpbottler_front";
    const BACK: &str = "openblocks:block/xpbottler_back";
    const SIDE: &str = "openblocks:block/xpbottler_sides";
    let [north, south, west, east] = match facing {
        "north" => [FRONT, BACK, SIDE, SIDE],
        "west" => [SIDE, SIDE, FRONT, BACK],
        "east" => [SIDE, SIDE, BACK, FRONT],
        _ => [BACK, FRONT, SIDE, SIDE],
    };
    let (bottom, top) = (
        "openblocks:block/xpbottler_bottom",
        "openblocks:block/xpbottler_top",
    );
    [bottom, top, north, south, west, east]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bottle_is_done_after_forty_ticks_of_work() {
        let mut progress = 0;
        for tick in 1..=WORK {
            assert_eq!(work(progress, true), (tick, false));
            progress = tick;
        }
        assert_eq!(work(progress, true), (0, true));
    }

    #[test]
    fn work_that_stops_starts_over() {
        assert_eq!(work(39, false), (0, false));
        assert_eq!(work(40, false), (0, false));
        assert_eq!(work(-5, true), (1, false));
    }

    #[test]
    fn the_tank_holds_the_points_of_a_bottle() {
        assert_eq!(capacity(20), 160);
    }

    #[test]
    fn the_front_is_where_it_faces_and_the_back_behind() {
        for (facing, front, back) in [
            ("north", 2, 3),
            ("south", 3, 2),
            ("west", 4, 5),
            ("east", 5, 4),
        ] {
            let sprites = sprites(facing);
            assert!(sprites[front].ends_with("front") && sprites[back].ends_with("back"));
        }
    }
}
