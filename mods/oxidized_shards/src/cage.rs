//! The soul cage: a spawner driven by the shard inside it.
//!
//! [`Cage::tick`] is one server tick of the original's `TESoulCage`. It says when a [`Wave`] is
//! due. The caller asks [`Wave::check_cap`] once, then the wave for one [`Try`] after the other,
//! counting the crowd before each, and hands the wave back to [`Cage::end_wave`].

use rekkit_core::grid::BlockPos;
use rekkit_core::hooks::ModBlockEntity;
use rekkit_core::util::XorShift64;

use crate::shard::Soul;

pub const MAX_TIER: u32 = 5;
/// Below this tier a cage needs a player near and its mobs may despawn.
const FREE_TIER: u32 = 3;
/// How near the player must be to the cage's centre, in blocks.
pub const PLAYER_RANGE: f64 = 16.0;

/// The port's own limit, as mobs of [`FREE_TIER`] and up never despawn: with this many living
/// cage-made mobs in [`in_cap_range`], a wave of such a tier is lost.
pub const MOB_CAP: u32 = 200;
/// How far from the cage's centre mobs count for [`MOB_CAP`], sideways, in blocks.
pub const CAP_RANGE: f64 = 128.0;

/// How far the crowd is counted around the cage's block, sideways and up and down.
const CROWD_SIDE: f64 = 8.0;
const CROWD_HEIGHT: f64 = 4.0;
/// How far from the cage's corner a mob may appear sideways.
const SPREAD: f64 = 4.0;

/// Mobs in a wave of this tier.
pub fn mob_count(tier: u32) -> u32 {
    match tier {
        ..=1 => 2,
        2 | 3 => 4,
        _ => 6,
    }
}

/// Ticks from one wave of this tier to the next.
pub fn delay(tier: u32) -> u32 {
    match tier {
        ..=1 => 400,
        2 => 200,
        3 | 4 => 100,
        _ => 40,
    }
}

/// What a shard put into the cage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filling {
    pub soul: Soul,
    /// 1 to [`MAX_TIER`].
    pub tier: u32,
}

/// A soul cage's state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cage {
    pub filling: Option<Filling>,
    /// The redstone signal as last read: on a neighbour's change and on filling.
    pub signal: bool,
    /// Ticks waited since the last wave.
    counter: u32,
}

impl Cage {
    /// Puts a shard's mob in, in place of any other; the next tick makes a wave. `signal` is the
    /// redstone signal at the cage at this moment.
    pub fn fill(&mut self, mob: &str, special: bool, tier: u32, signal: bool) {
        let tier = tier.clamp(1, MAX_TIER);
        self.signal = signal;
        self.filling = Some(Filling {
            soul: Soul {
                mob: mob.to_owned(),
                special,
            },
            tier,
        });
        self.counter = delay(tier);
    }

    /// One tick. `player_near` is whether a player is within [`PLAYER_RANGE`]. A wave that finds
    /// no player is lost: the whole delay runs again, and one tick more, as this one is not
    /// counted. A wave under a signal that stops it is given all the same: it has no try, but a
    /// full crowd costs it the tick like any other.
    ///
    /// Hand a wave to [`Cage::end_wave`] when it is over.
    pub fn tick(&mut self, player_near: bool) -> Option<Wave> {
        let tier = self.filling.as_ref()?.tier;
        let due = self.counter >= delay(tier);
        if due {
            self.counter = 0;
            if tier < FREE_TIER && !player_near {
                return None;
            }
        }
        self.counter += 1;

        let silenced = tier == MAX_TIER && self.signal;
        due.then(|| Wave::new(tier, silenced))
    }

    /// Ends the wave that this tick's [`Cage::tick`] gave. If the crowd or the cap stopped it, even
    /// after some of its mobs, the tick is not counted and the next wave comes one tick later.
    pub fn end_wave(&mut self, wave: &Wave) {
        if wave.lost {
            self.counter = 0;
        }
    }

    /// Writes all but the counter, under the original's names.
    pub fn save(&self, to: &mut ModBlockEntity) {
        let (mob, special, tier) = self.filling.as_ref().map_or(("", false, 0), |f| {
            (f.soul.mob.as_str(), f.soul.special, f.tier)
        });
        let (count, wait) = if tier == 0 {
            (0, 0)
        } else {
            (mob_count(tier), delay(tier))
        };
        for (name, value) in [
            ("mobType", mob.to_owned()),
            ("special", special.to_string()),
            ("mobCount", count.to_string()),
            ("delay", wait.to_string()),
            ("tier", tier.to_string()),
            ("signal", self.signal.to_string()),
        ] {
            to.nbt.insert(name.to_owned(), value);
        }
    }

    /// Reads what [`Cage::save`] wrote. The wait starts anew, and the wave's count and delay
    /// follow from the tier. Without a mob or a tier the cage is empty.
    pub fn load(from: &ModBlockEntity) -> Self {
        let text = |name: &str| from.nbt.get(name).map_or("", String::as_str);
        let mob = text("mobType");
        let tier = text("tier").parse::<u32>().unwrap_or(0).min(MAX_TIER);
        Self {
            filling: (!mob.is_empty() && tier > 0).then(|| Filling {
                soul: Soul {
                    mob: mob.to_owned(),
                    special: text("special") == "true",
                },
                tier,
            }),
            signal: text("signal") == "true",
            counter: 0,
        }
    }
}

/// Where one mob of a wave is tried. A bad place loses that mob.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Try {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Degrees, 0 to 360.
    pub yaw: f32,
}

/// A wave under way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wave {
    tier: u32,
    /// Tries left.
    left: u32,
    /// Whether the signal keeps its mobs from appearing.
    silenced: bool,
    /// Whether the crowd or the cap stopped it.
    lost: bool,
}

impl Wave {
    fn new(tier: u32, silenced: bool) -> Self {
        Self {
            tier,
            left: mob_count(tier),
            silenced,
            lost: false,
        }
    }

    fn lose(&mut self) {
        self.left = 0;
        self.lost = true;
    }

    /// Stops the wave if [`MOB_CAP`] is reached; to be asked before the first try. `cage_mobs`
    /// counts the living cage-made mobs [`in_cap_range`]; it is called only for a tier with a cap,
    /// and not for a wave that makes no mobs because of the signal.
    pub fn check_cap(&mut self, cage_mobs: impl FnOnce() -> u32) {
        if self.persistent() && !self.silenced && cage_mobs() >= MOB_CAP {
            self.lose();
        }
    }

    /// The crowd at which the wave stops.
    pub fn crowd_limit(&self) -> u32 {
        2 * mob_count(self.tier)
    }

    /// Whether this wave's mobs never despawn.
    pub fn persistent(&self) -> bool {
        self.tier >= FREE_TIER
    }

    /// Whether a mob needs only room and no liquid, not the light and ground of its kind.
    pub fn ignores_rules(&self) -> bool {
        self.tier == MAX_TIER
    }

    /// The place of the wave's next mob, or `None` when the wave is over. `crowd` is the number
    /// of its mob in [`crowd_box`] now, those of this wave included.
    pub fn next_try(&mut self, cage: BlockPos, crowd: u32, rng: &mut XorShift64) -> Option<Try> {
        // A wave with no try left is over, not lost, however full the crowd is now.
        if self.left == 0 {
            return None;
        }
        if crowd >= self.crowd_limit() {
            self.lose();
            return None;
        }
        if self.silenced {
            // No mob joins the crowd, so counting it once answers for every try.
            self.left = 0;
            return None;
        }
        self.left -= 1;
        let x = f64::from(cage.0) + offset(rng);
        let y = f64::from(cage.1) + (rng.next_u64() % 3) as f64 - 1.0;
        let z = f64::from(cage.2) + offset(rng);
        let yaw = (unit(rng) * 360.0) as f32;
        Some(Try { x, y, z, yaw })
    }
}

/// The box in which a cage's crowd is counted: its lowest and its highest corner.
pub fn crowd_box(cage: BlockPos) -> ([f64; 3], [f64; 3]) {
    let grow = [CROWD_SIDE, CROWD_HEIGHT, CROWD_SIDE];
    let corner = [cage.0, cage.1, cage.2].map(f64::from);
    (
        std::array::from_fn(|i| corner[i] - grow[i]),
        std::array::from_fn(|i| corner[i] + 1.0 + grow[i]),
    )
}

/// Whether a mob at `x`, `z` counts for the [`MOB_CAP`] of this cage. Its height does not matter.
pub fn in_cap_range(cage: BlockPos, x: f64, z: f64) -> bool {
    let (dx, dz) = (x - f64::from(cage.0) - 0.5, z - f64::from(cage.2) - 0.5);
    dx * dx + dz * dz <= CAP_RANGE * CAP_RANGE
}

/// From 0 up to but not including 1.
fn unit(rng: &mut XorShift64) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// Sideways distance from the cage's corner, most often small.
fn offset(rng: &mut XorShift64) -> f64 {
    (unit(rng) - unit(rng)) * SPREAD
}

#[cfg(test)]
mod tests {
    use super::*;

    const COW: &str = "minecraft:cow";
    const POS: BlockPos = BlockPos(10, 64, -20);
    /// Tier, mobs a wave, ticks between waves.
    const TIERS: [(u32, u32, u32); 5] = [
        (1, 2, 400),
        (2, 4, 200),
        (3, 4, 100),
        (4, 6, 100),
        (5, 6, 40),
    ];

    fn filled(tier: u32, signal: bool) -> Cage {
        let mut cage = Cage::default();
        cage.fill(COW, false, tier, signal);
        cage
    }

    /// The ticks, counted from 1, in which the cage makes a wave that may have mobs.
    fn waves(cage: &mut Cage, ticks: u32, near: bool) -> Vec<u32> {
        (1..=ticks)
            .filter(|_| cage.tick(near).is_some_and(|wave| !wave.silenced))
            .collect()
    }

    /// Runs a wave in which every try gives a mob; returns the mobs it made.
    fn run(mut wave: Wave, crowd: u32) -> u32 {
        let mut rng = XorShift64::new(7);
        let mut made = 0;
        while wave.next_try(POS, crowd + made, &mut rng).is_some() {
            made += 1;
        }
        made
    }

    #[test]
    fn each_tier_has_its_count_and_period() {
        for (tier, count, period) in TIERS {
            let mut cage = filled(tier, false);
            let wave = cage.tick(true).expect("a wave on the tick after filling");
            assert_eq!(wave.persistent(), tier >= 3);
            assert_eq!(wave.ignores_rules(), tier == 5);
            assert_eq!(run(wave, 0), count, "tier {tier}");
            assert_eq!(
                waves(&mut cage, 3 * period, true),
                [period, 2 * period, 3 * period],
                "tier {tier}"
            );
        }
    }

    #[test]
    fn an_empty_cage_does_nothing() {
        assert!(waves(&mut Cage::default(), 1000, true).is_empty());
    }

    #[test]
    fn a_wave_without_a_player_is_lost_at_tiers_1_and_2() {
        for (tier, _, period) in TIERS {
            let mut cage = filled(tier, false);
            assert_eq!(cage.tick(false).is_some(), tier >= 3, "tier {tier}");
            // The player comes at once, yet the whole delay runs, and the lost tick on top.
            let next = if tier < 3 { period + 1 } else { period };
            assert_eq!(waves(&mut cage, period + 1, true), [next], "tier {tier}");
        }
    }

    #[test]
    fn a_full_crowd_costs_a_tick_more() {
        let mut rng = XorShift64::new(7);
        for (tier, count, period) in TIERS {
            // The crowd is full at the first try, or only after one mob.
            for before in 0..2 {
                let mut cage = filled(tier, false);
                let mut wave = cage.tick(true).unwrap();
                for _ in 0..before {
                    assert!(wave.next_try(POS, 0, &mut rng).is_some());
                }
                assert!(wave.next_try(POS, 2 * count, &mut rng).is_none());
                cage.end_wave(&wave);
                assert_eq!(waves(&mut cage, period + 1, true), [period + 1]);
            }
        }
    }

    #[test]
    fn a_wave_that_had_all_its_tries_counts_its_tick() {
        let mut rng = XorShift64::new(7);
        for (tier, count, period) in TIERS {
            let mut cage = filled(tier, false);
            let mut wave = cage.tick(true).unwrap();
            for _ in 0..count {
                assert!(wave.next_try(POS, 0, &mut rng).is_some());
            }
            assert!(wave.next_try(POS, 2 * count, &mut rng).is_none());
            cage.end_wave(&wave);
            assert_eq!(waves(&mut cage, period, true), [period], "tier {tier}");
        }
    }

    #[test]
    fn the_cap_stops_waves_from_tier_3() {
        let mut rng = XorShift64::new(7);
        for (tier, _, period) in TIERS {
            for (mobs, full) in [(MOB_CAP - 1, false), (MOB_CAP, true)] {
                let mut cage = filled(tier, false);
                let mut wave = cage.tick(true).unwrap();
                let mut counted = false;
                wave.check_cap(|| {
                    counted = true;
                    mobs
                });
                assert_eq!(counted, tier >= 3);
                let lost = full && tier >= 3;
                assert_eq!(wave.next_try(POS, 0, &mut rng).is_none(), lost);
                cage.end_wave(&wave);
                let next = period + u32::from(lost);
                assert_eq!(waves(&mut cage, period + 1, true), [next], "tier {tier}");
            }
        }
    }

    #[test]
    fn the_cap_counts_128_blocks_sideways() {
        assert!(in_cap_range(POS, 10.5 + 128.0, -19.5));
        assert!(in_cap_range(POS, 10.5, -19.5 - 128.0));
        assert!(!in_cap_range(POS, 10.5 + 128.1, -19.5));
        assert!(!in_cap_range(POS, 10.5 + 100.0, -19.5 + 100.0));
    }

    #[test]
    fn the_crowd_stops_a_wave_midway() {
        for (tier, count, _) in TIERS {
            let limit = 2 * count;
            let wave = filled(tier, false).tick(true).unwrap();
            assert_eq!(wave.crowd_limit(), limit);
            assert_eq!(run(wave.clone(), limit - count), count);
            assert_eq!(run(wave.clone(), limit - 1), 1);
            assert_eq!(run(wave.clone(), limit), 0);
            assert_eq!(run(wave, limit + 5), 0);
        }
    }

    #[test]
    fn a_stopped_wave_does_not_go_on() {
        let mut wave = filled(1, false).tick(true).unwrap();
        let mut rng = XorShift64::new(1);
        assert_eq!(wave.next_try(POS, 4, &mut rng), None);
        assert_eq!(wave.next_try(POS, 0, &mut rng), None);
    }

    #[test]
    fn a_signal_stops_only_tier_5() {
        for (tier, _, period) in TIERS {
            let mut cage = filled(tier, false);
            cage.tick(true);
            cage.signal = true;
            let made = waves(&mut cage, period, true);
            assert_eq!(made.is_empty(), tier == 5, "tier {tier}");
            cage.signal = false;
            assert_eq!(waves(&mut cage, period, true), [period], "tier {tier}");
        }
    }

    #[test]
    fn a_full_crowd_costs_a_tick_more_under_a_signal_too() {
        let mut rng = XorShift64::new(7);
        for (crowd, next) in [(0, 40), (11, 40), (12, 41), (u32::MAX, 41)] {
            let mut cage = filled(5, true);
            let mut wave = cage.tick(true).unwrap();
            wave.check_cap(|| unreachable!("a silenced wave adds no mobs"));
            assert_eq!(wave.next_try(POS, crowd, &mut rng), None);
            cage.end_wave(&wave);
            cage.signal = false;
            assert_eq!(waves(&mut cage, 41, true), [next], "crowd {crowd}");
        }
    }

    #[test]
    fn a_tier_5_cage_filled_under_a_signal_has_no_first_wave() {
        assert!(waves(&mut filled(5, true), 100, true).is_empty());
        assert!(filled(4, true).tick(true).is_some());
    }

    #[test]
    fn a_new_filling_replaces_the_old() {
        let mut cage = filled(5, true);
        cage.tick(true);
        cage.fill("minecraft:skeleton", true, 1, false);
        let filling = cage.filling.clone().unwrap();
        assert_eq!(filling.soul.kind(), "minecraft:wither_skeleton");
        assert_eq!(filling.tier, 1);
        assert!(!cage.signal);
        assert_eq!(waves(&mut cage, 401, true), [1, 401]);
    }

    #[test]
    fn a_reload_keeps_the_filling_and_waits_the_whole_delay() {
        for (tier, _, period) in TIERS {
            let mut cage = Cage::default();
            cage.fill("minecraft:zombie", true, tier, false);
            waves(&mut cage, period - 5, true);
            let mut saved = ModBlockEntity::default();
            cage.save(&mut saved);
            assert!(!saved.nbt.contains_key("count"));

            let mut loaded = Cage::load(&saved);
            assert_eq!(loaded.filling, cage.filling);
            // The counter starts at 0, as in the original: `period` idle ticks, then the wave.
            assert_eq!(waves(&mut loaded, period + 1, true), [period + 1]);
        }
    }

    #[test]
    fn the_signal_and_an_empty_cage_are_saved() {
        let mut saved = ModBlockEntity::default();
        filled(5, true).save(&mut saved);
        assert!(Cage::load(&saved).signal);

        let mut saved = ModBlockEntity::default();
        Cage::default().save(&mut saved);
        assert_eq!(Cage::load(&saved), Cage::default());
        assert_eq!(Cage::load(&ModBlockEntity::default()), Cage::default());
    }

    #[test]
    fn tries_lie_around_the_corner_of_the_cage() {
        let mut rng = XorShift64::new(42);
        let mut heights = [0; 3];
        let mut west = 0;
        for _ in 0..1000 {
            let t = Wave::new(1, false).next_try(POS, 0, &mut rng).unwrap();
            assert!((t.x - 10.0).abs() < 4.0 && (t.z + 20.0).abs() < 4.0);
            assert!((0.0..=360.0).contains(&t.yaw));
            heights[(t.y - 63.0) as usize] += 1;
            west += u32::from(t.x < 10.0);
        }
        assert!(heights.iter().all(|&n| n > 250), "{heights:?}");
        assert!((400..600).contains(&west), "{west}");
    }

    #[test]
    fn the_crowd_box_is_the_block_grown() {
        assert_eq!(crowd_box(POS), ([2.0, 60.0, -28.0], [19.0, 69.0, -11.0]));
    }
}
