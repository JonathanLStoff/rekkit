//! The crane on a player's back (`ItemCraneBackpack`): its arm, and what it runs into.

pub const ITEM: &str = "openblocks:crane_backpack";

/// Where along the arm it is looked for a block, from the player.
const ALONG: [f64; 3] = [2.0, 1.3333333333333333, 0.6666666666666666];
/// The arm over the feet: that of a standing player's eyes and a little.
const UP: f64 = 1.62 + 0.2;
const HALF: f64 = 0.1;

/// A player's place, and which way they look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub at: [f64; 3],
    pub yaw: f32,
}

impl Stand {
    /// The boxes along the arm, low corner first.
    pub fn arm(&self) -> [[f64; 6]; 3] {
        let (sin, cos) = (f64::from(self.yaw) + 90.0).to_radians().sin_cos();
        let [x, y, z] = self.at;
        ALONG.map(|far| {
            let [x, y, z] = [x + far * cos, y + UP, z + far * sin];
            [x - HALF, y - HALF, z - HALF, x + HALF, y + HALF, z + HALF]
        })
    }
}

/// Where a player's arm was free the last time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Free {
    pub last: Option<Stand>,
}

impl Free {
    /// One tick: where the player goes back to, if the arm runs into something. The original
    /// holds one for good whose arm was in a block from the start, or where a block came since.
    pub fn check(&mut self, now: Stand, hits: impl Fn(&Stand) -> bool) -> Option<Stand> {
        if !hits(&now) {
            self.last = Some(now);
            return None;
        }
        self.last = self.last.filter(|last| !hits(last));
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand(z: f64) -> Stand {
        Stand {
            at: [0.5, 64.0, z],
            yaw: 0.0,
        }
    }

    /// A wall from z 2 on.
    fn wall(stand: &Stand) -> bool {
        stand.arm().iter().any(|part| part[5] > 2.0)
    }

    #[test]
    fn three_places_along_the_arm_at_the_height_of_the_eyes() {
        let arm = stand(0.0).arm();
        let middles = arm.map(|part| ((part[2] + part[5]) / 2.0 * 1000.0).round() / 1000.0);
        assert_eq!(middles, [2.0, 1.333, 0.667]);
        assert!(arm.iter().all(|part| {
            (part[1] - 65.72).abs() < 1e-9 && (part[4] - part[1] - 0.2).abs() < 1e-9
        }));
    }

    #[test]
    fn goes_back_to_where_the_arm_was_free() {
        let mut free = Free::default();
        assert_eq!(free.check(stand(-0.5), wall), None);
        assert_eq!(free.check(stand(0.2), wall), Some(stand(-0.5)));
        assert_eq!(free.check(stand(-0.3), wall), None);
        assert_eq!(free.check(stand(0.2), wall), Some(stand(-0.3)));
    }

    #[test]
    fn holds_nobody_for_good() {
        let mut free = Free::default();
        assert_eq!(free.check(stand(0.2), wall), None);
        assert_eq!(free.check(stand(-0.5), wall), None);
        let everywhere = |_: &Stand| true;
        assert_eq!(free.check(stand(-0.4), everywhere), None);
    }
}
