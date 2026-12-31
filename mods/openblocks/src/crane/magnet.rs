//! The magnet before a player who wears the crane (`EntityMagnet`, `EntityPlayerTarget`).

/// Its width and its height with nothing on it.
pub const SIZE: f64 = 0.5;
/// So far before its owner it hangs.
const ARM: f64 = 2.0;
/// Its owner's height. The original's server knows only this, also of one who sneaks.
const PLAYER: f64 = 1.8;

/// Width and height, with what hangs on it (its width and height). The magnet's feet are those of
/// what it carries: the half block the original adds for a player is the one the game of its time
/// takes off for him.
pub fn size(load: Option<[f64; 2]>) -> [f64; 2] {
    match load {
        Some([width, height]) => [width.max(SIZE), SIZE + height],
        None => [SIZE; 2],
    }
}

/// Where the top of the magnet belongs.
pub fn top(owner: [f64; 3], yaw: f32, length: f64) -> [f64; 3] {
    let [x, y, z] = owner;
    let (sin, cos) = (f64::from(yaw) + 90.0).to_radians().sin_cos();
    [x + ARM * cos, y + PLAYER - length, z + ARM * sin]
}

/// Where its feet belong.
pub fn target(owner: [f64; 3], yaw: f32, length: f64, height: f64) -> [f64; 3] {
    let [x, y, z] = top(owner, yaw, length);
    [x, y - height, z]
}

/// What `EntityPlayerTarget.isValid` asks of the owner.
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
        // A block hangs just over the ground before its owner.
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
