pub const SIZE: f64 = 0.5;
const ARM: f64 = 2.0;
const PLAYER: f64 = 1.8;

pub fn size(load: Option<[f64; 2]>) -> [f64; 2] {
    match load {
        Some([width, height]) => [width.max(SIZE), SIZE + height],
        None => [SIZE; 2],
    }
}

pub fn top(owner: [f64; 3], yaw: f32, length: f64) -> [f64; 3] {
    let [x, y, z] = owner;
    let (sin, cos) = (f64::from(yaw) + 90.0).to_radians().sin_cos();
    [x + ARM * cos, y + PLAYER - length, z + ARM * sin]
}

pub fn target(owner: [f64; 3], yaw: f32, length: f64, height: f64) -> [f64; 3] {
    let [x, y, z] = top(owner, yaw, length);
    [x, y - height, z]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owner {
    pub alive: bool,
    pub wears_crane: bool,
}

impl Owner {
    pub fn has_magnet(self) -> bool {
        self.alive && self.wears_crane
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f64; 3], b: [f64; 3]) {
        assert!(
            a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9),
            "{a:?} {b:?}"
        );
    }

    #[test]
    fn hangs_two_blocks_ahead_a_line_under_the_head() {
        let feet = [10.0, 64.0, -3.0];
        close(target(feet, 0.0, 0.25, SIZE), [10.0, 65.05, -1.0]);
        close(target(feet, -90.0, 0.25, SIZE), [12.0, 65.05, -3.0]);
        close(target(feet, 180.0, 10.0, SIZE), [10.0, 55.3, -5.0]);
    }

    #[test]
    fn makes_room_for_what_hangs_on_it() {
        assert_eq!(size(None), [0.5, 0.5]);
        assert_eq!(size(Some([0.925, 1.0])), [0.925, 1.5]);
        assert_eq!(size(Some([0.25, 0.25])), [0.5, 0.75]);
        let [_, height] = size(Some([0.925, 1.0]));
        close(target([0.0; 3], 0.0, 0.25, height), [0.0, 0.05, 2.0]);
    }

    #[test]
    fn is_there_for_a_living_wearer_only() {
        let owner = |alive, wears_crane| Owner { alive, wears_crane };
        assert!(owner(true, true).has_magnet());
        assert!(!owner(false, true).has_magnet() && !owner(true, false).has_magnet());
    }
}
