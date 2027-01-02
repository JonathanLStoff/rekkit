const UP: f64 = 0.1;
const DOWN: f64 = -0.9;
const GRAVITY: f64 = 0.04;

pub fn cell([x, y, z]: [i32; 3], mut roll: impl FnMut(i32) -> i32) -> Option<[i32; 3]> {
    (roll(6) == 0).then(|| [x + roll(20) - 10, y + roll(2) - 1, z + roll(20) - 10])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    speed: f64,
    pub falls: bool,
}

impl Default for Flight {
    fn default() -> Self {
        Self {
            speed: UP,
            falls: false,
        }
    }
}

impl Flight {
    pub fn falling() -> Self {
        Self {
            speed: DOWN,
            falls: true,
        }
    }

    pub fn step(&mut self, head: f64, top: f64) -> f64 {
        if self.falls {
            self.speed -= GRAVITY;
            self.speed
        } else {
            self.speed.min(top - head).max(0.0)
        }
    }

    pub fn moved(&mut self, way: f64, gone: f64) -> bool {
        let is_stopped = (way - gone).abs() > 1e-5;
        if is_stopped && !self.falls {
            self.speed = 0.0;
        }
        is_stopped && self.falls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_try_in_six_for_a_cell_of_the_field() {
        assert_eq!(cell([0; 3], |_| 1), None);
        assert_eq!(cell([5, 64, -5], |_| 0), Some([-5, 63, -15]));
        let mut first = true;
        let last = cell([0; 3], |below| {
            if std::mem::take(&mut first) {
                0
            } else {
                below - 1
            }
        });
        assert_eq!(last, Some([9, 0, 9]));
    }

    #[test]
    fn rises_a_tenth_a_tick_up_to_the_top() {
        let mut flight = Flight::default();
        assert!((flight.step(70.0, 320.0) - 0.1).abs() < 1e-9);
        assert!((flight.step(319.96, 320.0) - 0.04).abs() < 1e-9);
        assert_eq!(flight.step(321.0, 320.0), 0.0);
        assert!(!flight.moved(0.1, 0.1));
        assert!(!flight.moved(0.1, 0.0));
        assert_eq!(flight.step(70.0, 320.0), 0.0);
    }

    #[test]
    fn falls_ever_faster_until_it_stands() {
        let mut flight = Flight::falling();
        assert!((flight.step(0.0, 0.0) + 0.94).abs() < 1e-9);
        let way = flight.step(0.0, 0.0);
        assert!((way + 0.98).abs() < 1e-9);
        assert!(!flight.moved(way, way));
        assert!(flight.moved(way, -0.3));
    }
}
