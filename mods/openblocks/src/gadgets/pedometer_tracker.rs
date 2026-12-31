//! What a pedometer measures (`PedometerHandler`). It lives in the player's client only and is
//! never saved: the original starts over with every new client player too.

/// A walk being measured.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    start: [f64; 3],
    start_time: i64,
    last: [f64; 3],
    last_time: i64,
    distance: f64,
    data: Option<Data>,
}

/// The walk at its last update. The original also has a "last check" that nothing ever moves away
/// from the start, so its distance, time and speed are those of the straight line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Data {
    pub start: [f64; 3],
    /// Ticks since the start.
    pub time: i64,
    pub distance: f64,
    pub straight_line: f64,
    /// Blocks a tick, as every speed here.
    pub speed: f64,
}

/// Where the original's client says its own player is: at their eyes, not at the feet.
pub fn place([x, y, z]: [f64; 3]) -> [f64; 3] {
    const EYES: f64 = 1.62;
    [x, y + EYES, z]
}

impl Walk {
    pub fn start(at: [f64; 3], time: i64) -> Self {
        Self {
            start: at,
            start_time: time,
            last: at,
            last_time: time,
            distance: 0.0,
            data: None,
        }
    }

    /// Runs once a tick for each pedometer carried, so a second one finds no time gone by and
    /// leaves the speed at 0, as in the original.
    pub fn update(&mut self, at: [f64; 3], time: i64) {
        let step = distance(at, self.last);
        let speed = per_tick(step, time.wrapping_sub(self.last_time));
        self.last = at;
        self.last_time = time;
        self.distance += step;
        self.data = Some(Data {
            start: self.start,
            time: time.wrapping_sub(self.start_time),
            distance: self.distance,
            straight_line: distance(at, self.start),
            speed,
        });
    }

    /// None before the first update.
    pub fn data(&self) -> Option<Data> {
        self.data
    }
}

impl Data {
    pub fn average_speed(&self) -> f64 {
        per_tick(self.distance, self.time)
    }

    pub fn straight_line_speed(&self) -> f64 {
        per_tick(self.straight_line, self.time)
    }
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let squares = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b));
    squares.sum::<f64>().sqrt()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a float counts ticks exactly for longer than any world lasts"
)]
fn per_tick(distance: f64, ticks: i64) -> f64 {
    if ticks == 0 {
        0.0
    } else {
        distance / ticks as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_up_the_way_walked() {
        let mut walk = Walk::start([0.0, 64.0, 0.0], 100);
        assert_eq!(walk.data(), None);
        walk.update([3.0, 64.0, 0.0], 101);
        walk.update([3.0, 64.0, 4.0], 105);
        let data = walk.data().unwrap();
        assert_eq!(data.start, [0.0, 64.0, 0.0]);
        assert_eq!((data.time, data.distance), (5, 7.0));
        assert_eq!((data.straight_line, data.speed), (5.0, 1.0));
        assert_eq!(data.average_speed(), 1.4);
        assert_eq!(data.straight_line_speed(), 1.0);
    }

    #[test]
    fn no_time_is_no_speed() {
        let mut walk = Walk::start([0.0; 3], 7);
        walk.update([2.0, 0.0, 0.0], 7);
        let data = walk.data().unwrap();
        assert_eq!((data.distance, data.speed), (2.0, 0.0));
        assert_eq!(
            (data.average_speed(), data.straight_line_speed()),
            (0.0, 0.0)
        );
    }

    #[test]
    fn a_second_pedometer_only_stills_the_speed() {
        let mut walk = Walk::start([0.0; 3], 0);
        walk.update([2.0, 0.0, 0.0], 1);
        walk.update([2.0, 0.0, 0.0], 1);
        let data = walk.data().unwrap();
        assert_eq!((data.distance, data.speed), (2.0, 0.0));
    }
}
