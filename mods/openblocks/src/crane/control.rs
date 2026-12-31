pub const ITEM: &str = "openblocks:crane_control";
pub const HOLD: i32 = 72000;
const SAME_CLICK: i64 = 5;
const WIDER: f64 = 0.25;
const LOWER: f64 = 1.0;
const UNDER: f64 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clicks {
    last: Option<i64>,
}

impl Clicks {
    pub fn counts(&mut self, now: i64) -> bool {
        let same = |last| (0..=SAME_CLICK).contains(&(now - last));
        if self.last.is_some_and(same) {
            return false;
        }
        self.last = Some(now);
        true
    }
}

pub fn reach([low, high]: [[f64; 3]; 2]) -> [[f64; 3]; 2] {
    [
        [low[0] - WIDER, low[1] - LOWER, low[2] - WIDER],
        [high[0] + WIDER, high[1], high[2] + WIDER],
    ]
}

pub fn under([x, y, z]: [f64; 3]) -> [i32; 3] {
    [x, y - UNDER, z].map(|c| c.floor() as i32)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub in_use: bool,
    pub extending: bool,
    pub carries: bool,
    pub over_something: bool,
}

pub fn picture(crane: Option<Shown>) -> &'static str {
    match crane {
        Some(crane) if crane.in_use && crane.extending => "down",
        Some(crane) if crane.in_use => "up",
        Some(crane) if crane.carries => "locked",
        Some(crane) if crane.over_something => "detected",
        _ => "idle",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_within_five_ticks_is_the_same_one() {
        let mut clicks = Clicks::default();
        let counted = [100, 101, 105, 106, 111, 112, 40, 45].map(|now| clicks.counts(now));
        assert_eq!(
            counted,
            [true, false, false, true, false, true, true, false]
        );
    }

    #[test]
    fn reaches_a_block_lower_and_a_quarter_wider() {
        let magnet = [[-0.25, 1.05, 1.75], [0.25, 1.55, 2.25]];
        let [low, high] = reach(magnet);
        assert_eq!(low.map(|c| (c * 100.0).round()), [-50.0, 5.0, 150.0]);
        assert_eq!(high.map(|c| (c * 100.0).round()), [50.0, 155.0, 250.0]);
        assert_eq!(under([-0.1, 65.05, 2.0]), [-1, 64, 2]);
        assert_eq!(under([0.0, 64.45, 0.0]), [0, 63, 0]);
    }

    #[test]
    fn shows_what_the_crane_does() {
        let all = Shown {
            in_use: true,
            extending: true,
            carries: true,
            over_something: true,
        };
        assert_eq!(picture(Some(all)), "down");
        let up = Shown {
            extending: false,
            ..all
        };
        assert_eq!(picture(Some(up)), "up");
        let still = Shown {
            in_use: false,
            ..all
        };
        assert_eq!(picture(Some(still)), "locked");
        let empty = Shown {
            carries: false,
            ..still
        };
        assert_eq!(picture(Some(empty)), "detected");
        assert_eq!(picture(Some(Shown::default())), "idle");
        assert_eq!(picture(None), "idle");
    }
}
