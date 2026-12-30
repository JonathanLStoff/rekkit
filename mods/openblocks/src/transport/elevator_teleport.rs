//! The key that starts an elevator, and the ride (`PlayerMovementManager`, `ElevatorActionEvent`,
//! `ElevatorActionHandler#activate`).

use super::elevator_search::Way;

/// The keys as they were in the tick before.
#[derive(Debug, Default)]
pub struct Keys {
    jump: bool,
    sneak: bool,
}

impl Keys {
    /// The ways a tick's keys ask for: only a key that was up before counts.
    pub fn pressed(&mut self, jump: bool, sneak: bool) -> impl Iterator<Item = Way> + use<> {
        let up = (jump && !self.jump).then_some(Way::Up);
        let down = (sneak && !self.sneak).then_some(Way::Down);
        *self = Self { jump, sneak };
        up.into_iter().chain(down)
    }
}

/// What the client sends: the way, and nothing else. The server knows where the player stands.
pub fn write(way: Way) -> Vec<u8> {
    vec![match way {
        Way::Up => 0,
        Way::Down => 1,
    }]
}

pub fn read(bytes: &[u8]) -> Option<Way> {
    match bytes {
        [0] => Some(Way::Up),
        [1] => Some(Way::Down),
        _ => None,
    }
}

/// The cell under a player's feet.
pub fn under(feet: [f64; 3]) -> [i32; 3] {
    let [x, y, z] = feet.map(|v| v.floor() as i32);
    [x, y.saturating_sub(1), z]
}

/// Where a player lands who rides from the elevator at `from` to the one `y` high.
pub fn lands(feet: [f64; 3], from: [i32; 3], y: i32, centred: bool) -> [f64; 3] {
    let y = f64::from(y) + 1.1;
    if centred {
        [f64::from(from[0]) + 0.5, y, f64::from(from[2]) + 0.5]
    } else {
        [feet[0], y, feet[2]]
    }
}

/// The points a player has in all, at `level` with the bar filled to `progress`.
pub fn points(level: i32, progress: f32) -> i32 {
    let bar = points_at(level.saturating_add(1)).saturating_sub(points_at(level));
    points_at(level).saturating_add((progress * bar as f32).round() as i32)
}

/// The level and the points into it that `points` make.
pub fn level_of(points: i32) -> (i32, i32) {
    let points = points.max(0);
    let (mut low, mut high) = (0, 30_000);
    while high - low > 1 {
        let middle = low + (high - low) / 2;
        if points_at(middle) <= points {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low, points - points_at(low))
}

/// The points of all levels below `level`, by today's game.
fn points_at(level: i32) -> i32 {
    let level = i64::from(level.max(0));
    let points = match level {
        0..=16 => level * level + 6 * level,
        17..=31 => (5 * level * level - 81 * level + 720) / 2,
        _ => (9 * level * level - 325 * level + 4440) / 2,
    };
    i32::try_from(points).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_counts_once_until_it_is_let_go() {
        let mut keys = Keys::default();
        let mut press = |jump, sneak| keys.pressed(jump, sneak).collect::<Vec<_>>();
        assert_eq!(press(false, false), []);
        assert_eq!(press(true, false), [Way::Up]);
        assert_eq!(press(true, false), []);
        assert_eq!(press(true, true), [Way::Down]);
        assert_eq!(press(false, false), []);
        assert_eq!(press(true, true), [Way::Up, Way::Down]);
    }

    #[test]
    fn a_message_is_read_as_written_and_others_are_refused() {
        for way in [Way::Up, Way::Down] {
            assert_eq!(read(&write(way)), Some(way));
        }
        assert_eq!(read(&[]), None);
        assert_eq!(read(&[2]), None);
        assert_eq!(read(&[0, 0]), None);
    }

    #[test]
    fn the_elevator_is_the_cell_under_the_feet() {
        assert_eq!(under([0.5, 101.0, -0.5]), [0, 100, -1]);
        assert_eq!(under([0.5, 101.42, 3.0]), [0, 100, 3]);
    }

    #[test]
    fn a_ride_ends_a_little_above_the_elevator() {
        let feet = [3.2, 65.0, -7.9];
        assert_eq!(lands(feet, [3, 64, -8], 70, false), [3.2, 71.1, -7.9]);
        assert_eq!(lands(feet, [3, 64, -8], 70, true), [3.5, 71.1, -7.5]);
    }

    #[test]
    fn points_and_levels_agree() {
        assert_eq!(points(0, 0.0), 0);
        assert_eq!(points(5, 0.0), 55);
        assert_eq!(points(30, 0.0), 1395);
        assert_eq!(points(5, 0.5), 64);
        for total in (0..5000).chain([1_000_000, 2_000_000_000]) {
            let (level, into) = level_of(total);
            assert!(into >= 0 && points_at(level) + into == total, "{total}");
            assert!(points_at(level + 1) > total);
        }
        assert_eq!(level_of(55), (5, 0));
        assert_eq!(level_of(-3), (0, 0));
    }
}
