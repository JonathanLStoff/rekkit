//! The healer (`TileEntityHealBlock`): what it gives, when, and to whom.

const PERIOD: i64 = 20;

/// An effect as the original's `PotionEffect` has it: `ticks` long, `amplifier` counted from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dose {
    pub effect: &'static str,
    pub ticks: i32,
    pub amplifier: i32,
}

/// Given together. One tick is enough: at amplifier 10 regeneration heals on every tick it lasts.
pub const DOSES: [Dose; 2] = [
    Dose {
        effect: "minecraft:regeneration",
        ticks: 1,
        amplifier: 10,
    },
    Dose {
        effect: "minecraft:saturation",
        ticks: 1,
        amplifier: 0,
    },
];

/// Whether the healers work in this tick of the level: all of them in the same one.
pub fn works_at(game_time: i64) -> bool {
    game_time.rem_euclid(PERIOD) == 0
}

/// The box whose players are healed: the block's own cell and the one above it.
pub fn reach([x, y, z]: [i32; 3]) -> ([f64; 3], [f64; 3]) {
    let low = [x, y, z].map(f64::from);
    (low, [low[0] + 1.0, low[1] + 2.0, low[2] + 1.0])
}

pub fn heals(creative: bool) -> bool {
    !creative
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_once_in_twenty_ticks_of_the_level() {
        assert_eq!((0..100).filter(|&time| works_at(time)).count(), 5);
        assert!(works_at(40));
        assert!(!works_at(41));
        assert!(works_at(-20));
    }

    #[test]
    fn reaches_one_cell_above_the_block_and_no_further() {
        assert_eq!(reach([3, 64, -5]), ([3.0, 64.0, -5.0], [4.0, 66.0, -4.0]));
    }

    #[test]
    fn gives_nothing_to_a_creative_player() {
        assert!(heals(false));
        assert!(!heals(true));
    }

    #[test]
    fn gives_regeneration_eleven_and_saturation_one_for_a_tick() {
        let given = DOSES.map(|dose| (dose.effect, dose.ticks, dose.amplifier));
        assert_eq!(
            given,
            [
                ("minecraft:regeneration", 1, 10),
                ("minecraft:saturation", 1, 0)
            ]
        );
    }
}
