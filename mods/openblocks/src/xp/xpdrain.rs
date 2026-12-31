const SEARCH: i64 = 100;
const SOUND: i64 = 4;
const MOST: u32 = 4;
const ORBS: f64 = 0.3;

pub fn searches_at(time: i64) -> bool {
    time.rem_euclid(SEARCH) == 0
}

pub fn sounds_at(time: i64) -> bool {
    time.rem_euclid(SOUND) == 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Below {
    Passed,
    Tank,
    Stops,
}

impl Below {
    pub fn of(air: bool, has_entity: bool, holds_fluids: bool, opaque: bool) -> Self {
        match (air, has_entity) {
            (true, _) => Self::Passed,
            (_, false) => Self::Stops,
            _ if holds_fluids => Self::Tank,
            _ if opaque => Self::Stops,
            _ => Self::Passed,
        }
    }
}

pub fn find(y: i32, lowest: i32, mut below: impl FnMut(i32) -> Below) -> Option<i32> {
    for at in (lowest + 1..y).rev() {
        match below(at) {
            Below::Passed => {}
            Below::Tank => return Some(at),
            Below::Stops => break,
        }
    }
    None
}

type Box3 = ([f64; 3], [f64; 3]);

pub fn cell(pos: [i32; 3]) -> Box3 {
    let low = pos.map(f64::from);
    (low, low.map(|c| c + 1.0))
}

pub fn floor(pos: [i32; 3]) -> Box3 {
    let (low, mut high) = cell(pos);
    high[1] = low[1] + ORBS;
    (low, high)
}

pub fn offered(level: u32, points: u32) -> u32 {
    if level > 0 {
        MOST
    } else {
        points.min(MOST)
    }
}

fn size_of(level: u32) -> u32 {
    match level {
        0..=14 => 7 + level * 2,
        15..=29 => 37 + (level - 15) * 5,
        _ => (level - 30).saturating_mul(9).saturating_add(112),
    }
}

pub fn without(level: u32, points: u32, lost: u32) -> (u32, u32) {
    let (mut level, mut points, mut lost) = (level, points, lost);
    while lost > points && level > 0 {
        lost -= points;
        level -= 1;
        points = size_of(level);
    }
    (level, points.saturating_sub(lost))
}

pub fn whole_orbs(count: u32, mb: u32, room: u32) -> u32 {
    room.checked_div(mb).map_or(count, |fit| fit.min(count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_every_hundred_ticks() {
        assert!(searches_at(0) && searches_at(300) && !searches_at(301));
        assert_eq!((0..100).filter(|&t| sounds_at(t)).count(), 25);
    }

    #[test]
    fn a_chest_is_passed_and_glass_is_not() {
        assert_eq!(Below::of(true, false, false, false), Below::Passed);
        assert_eq!(Below::of(false, true, false, false), Below::Passed);
        assert_eq!(Below::of(false, true, true, true), Below::Tank);
        assert_eq!(Below::of(false, true, false, true), Below::Stops);
        assert_eq!(Below::of(false, false, false, false), Below::Stops);
        assert_eq!(Below::of(false, false, true, false), Below::Stops);
    }

    #[test]
    fn finds_the_first_tank_and_nothing_behind_a_block() {
        let world = |at: i32| match at {
            60 | 40 => Below::Tank,
            50 => Below::Stops,
            _ => Below::Passed,
        };
        assert_eq!(find(70, -64, world), Some(60));
        assert_eq!(find(60, -64, world), None);
        assert_eq!(find(50, -64, world), Some(40));
        assert_eq!(find(41, 40, world), None);
        assert_eq!(find(-64, -64, world), None);
    }

    #[test]
    fn orbs_are_taken_low_and_players_in_the_whole_cell() {
        assert_eq!(cell([1, 2, -3]), ([1.0, 2.0, -3.0], [2.0, 3.0, -2.0]));
        assert_eq!(floor([1, 2, -3]).1, [2.0, 2.3, -2.0]);
    }

    #[test]
    fn four_points_a_tick_or_what_there_is() {
        assert_eq!(offered(0, 0), 0);
        assert_eq!(offered(0, 3), 3);
        assert_eq!(offered(0, 6), 4);
        assert_eq!(offered(1, 0), 4);
    }

    #[test]
    fn a_player_goes_down_a_level_without_losing_more() {
        assert_eq!(without(30, 100, 4), (30, 96));
        assert_eq!(without(30, 4, 4), (30, 0));
        assert_eq!(without(30, 1, 4), (29, size_of(29) - 3));
        assert_eq!(without(1, 0, 4), (0, 3));
        assert_eq!(without(0, 3, 9), (0, 0));
        assert_eq!((0..30).map(size_of).sum::<u32>(), 1395);
    }

    #[test]
    fn an_orb_goes_whole_or_not_at_all() {
        assert_eq!(whole_orbs(1, 200, 199), 0);
        assert_eq!(whole_orbs(1, 200, 200), 1);
        assert_eq!(whole_orbs(5, 200, 700), 3);
        assert_eq!(whole_orbs(2, 0, 0), 2);
    }
}
