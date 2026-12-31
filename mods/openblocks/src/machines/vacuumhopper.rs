use crate::xp::liquid_xp::level_to_liquid;

pub const SLOTS: usize = 10;
pub const XP_OUT: u32 = 50;
pub const ITEMS_OUT: u32 = 64;

pub fn capacity(ratio: i32) -> u32 {
    level_to_liquid(5, ratio)
}

pub fn gives_at(now: i64) -> bool {
    now % 10 == 0
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub points: u32,
    pub left: Option<(u32, u32)>,
    pub spilt: u32,
}

pub fn share(value: u32, count: u32, room: u32) -> Share {
    if value == 0 || count == 0 {
        return Share {
            points: 0,
            left: None,
            spilt: 0,
        };
    }
    let whole = (room / value).min(count);
    let stay = count - whole;
    let part = if stay > 0 { room - whole * value } else { 0 };
    let (left, spilt) = match (stay, part) {
        (0, _) => (None, 0),
        (_, 0) => (Some((value, stay)), 0),
        (1, _) => (Some((value - part, 1)), 0),
        _ => (Some((value, stay - 1)), value - part),
    };
    Share {
        points: whole * value + part,
        left,
        spilt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tank_holds_eighty_five_points() {
        assert_eq!(capacity(20), 1700);
    }

    #[test]
    fn sides_are_served_every_tenth_tick() {
        let due: Vec<_> = (0..31).filter(|now| gives_at(*now)).collect();
        assert_eq!(due, [0, 10, 20, 30]);
    }

    #[test]
    fn an_orb_too_big_for_the_tank_keeps_the_rest() {
        let left = |left, points| Share {
            points,
            left,
            spilt: 0,
        };
        assert_eq!(share(100, 1, 85), left(Some((15, 1)), 85));
        assert_eq!(share(85, 1, 85), left(None, 85));
        assert_eq!(share(1, 1, 0), left(Some((1, 1)), 0));
        assert_eq!(share(0, 1, 5), left(None, 0));
    }

    #[test]
    fn no_point_is_lost_or_made() {
        for value in 1..12 {
            for count in 1..6 {
                for room in 0..80 {
                    let share = share(value, count, room);
                    let kept = share.left.map_or(0, |(value, count)| value * count);
                    assert_eq!(share.points + kept + share.spilt, value * count);
                    assert_eq!(share.points, room.min(value * count));
                    assert!(share
                        .left
                        .is_none_or(|(value, count)| value > 0 && count > 0));
                }
            }
        }
    }
}
