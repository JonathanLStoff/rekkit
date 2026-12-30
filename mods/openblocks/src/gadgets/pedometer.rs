//! The pedometer (`ItemPedometer`): the lines it shows and when its needle moves.

use super::pedometer_tracker::Data;

/// The hotbar slots in which a pedometer counts.
pub const SLOTS: usize = 9;

/// The lang keys of a click's answers, all behind `openblocks.misc.pedometer.`.
pub const STARTED: &str = "tracking_started";
pub const RESET: &str = "tracking_reset";

/// The lines a click on a running pedometer shows, below an empty one: lang key (the original's,
/// its misspelt ones too) and what stands in it.
pub fn lines(data: &Data) -> [(&'static str, String); 10] {
    let [x, y, z] = data.start.map(|at| rounded(at, 1));
    let straight_line = metres(data.straight_line);
    let straight_line_speed = speed(data.straight_line_speed());
    let time = data.time.to_string();
    [
        ("start_point", format!("{x} {y} {z}")),
        ("speed", speed(data.speed)),
        ("avg_speed", speed(data.average_speed())),
        ("total_distance", metres(data.distance)),
        ("straght_line_distance", straight_line.clone()),
        ("straigh_line_speed", straight_line_speed.clone()),
        ("last_check_speed", straight_line_speed),
        ("last_check_distance", straight_line),
        ("last_check_time", time.clone()),
        ("total_time", time),
    ]
}

/// Whether the pedometer in the hand of a player with this velocity shows its moving picture.
pub fn moves(velocity: [f64; 3]) -> bool {
    velocity.iter().map(|v| v * v).sum::<f64>() > 0.01
}

fn metres(distance: f64) -> String {
    format!("{} m", rounded(distance, 0))
}

fn speed(speed: f64) -> String {
    format!("{} m/tick", rounded(speed, 2))
}

/// Java rounds a half away from 0, Rust to the even digit.
fn rounded(value: f64, digits: usize) -> String {
    let scale = [1.0, 10.0, 100.0][digits];
    format!("{:.digits$}", (value * scale).round() / scale)
}

#[cfg(test)]
mod tests {
    use super::super::pedometer_tracker::Walk;
    use super::*;

    #[test]
    fn the_lines_of_a_walk() {
        let mut walk = Walk::start([0.25, 64.0, -1.5], 0);
        walk.update([20.25, 64.0, -1.5], 5);
        walk.update([10.25, 64.0, -1.5], 8);
        let lines = lines(&walk.data().unwrap());
        assert_eq!(
            lines.each_ref().map(|(_, text)| text.as_str()),
            [
                "0.3 64.0 -1.5",
                "3.33 m/tick",
                "3.75 m/tick",
                "30 m",
                "10 m",
                "1.25 m/tick",
                "1.25 m/tick",
                "10 m",
                "8",
                "8",
            ]
        );
    }

    #[test]
    fn halves_round_up() {
        assert_eq!(metres(0.5), "1 m");
        assert_eq!(metres(2.5), "3 m");
        assert_eq!(speed(0.125), "0.13 m/tick");
    }

    #[test]
    fn standing_and_sneaking_are_still() {
        // On the ground gravity alone is left.
        assert!(!moves([0.0, -0.0784, 0.0]));
        assert!(!moves([0.05, -0.0784, 0.0]));
        assert!(moves([0.0, -0.0784, 0.118]));
        assert!(!moves([f64::NAN; 3]));
    }
}
