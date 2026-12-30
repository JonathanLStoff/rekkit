//! The infernal furnace's heart (`TileArcaneFurnace`): what it holds, how long an item takes, and what it
//! throws out of its front.

use serde::{Deserialize, Serialize};

use crate::aspects::aspect::Aspect;
use crate::bellows::Facing;
use crate::hungry_chest::Held;

pub const BLOCK: &str = "thaumrust_3:infernal_furnace";
/// The values of the state property `part` of the heart and of the bars in the front.
pub const HEART: &str = "0";
pub const BARS: &str = "10";

pub const SLOTS: usize = 32;
/// The vis each item costs.
pub const VIS: i32 = 1;
/// More bellows than this add nothing.
const MOST_BELLOWS: u32 = 3;

/// The upward speed an item in the lava gets each tick; gravity makes it sink slowly.
const SINKING: f64 = 0.025;
/// What a living thing in the lava takes, and how long it burns, in ticks.
pub const DAMAGE: f32 = 3.0;
pub const BURNING: i32 = 200;

/// The sound of an item that burns (`random.fizz`).
pub const FIZZ: &str = "minecraft:block.fire.extinguish";
pub const FIZZ_VOLUME: f32 = 0.3;
/// The sound of the sparks a smelt throws out of the front (`liquid.lavapop`), and how many there are.
pub const POP: &str = "minecraft:block.lava.pop";
pub const SPARKS: i32 = 5;

/// How far a thrown item and a thrown orb may stray sideways.
pub const ITEM_SPREAD: f64 = 0.03;
pub const ORB_SPREAD: f64 = 0.025;

/// The pitch of [`FIZZ`] from two draws of 0 to 1.
pub fn fizz_pitch(a: f32, b: f32) -> f32 {
    2.6 + (a - b) * 0.8
}

/// The volume and pitch of [`POP`] from two draws of 0 to 1.
pub fn pop_sound(a: f32, b: f32) -> (f32, f32) {
    (0.1 + a * 0.1, 0.9 + b * 0.15)
}

/// What a tick asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Nothing cooks: [`start`](Furnace::start) if there is something to smelt.
    Idle,
    Cooking,
    /// The time is up: smelt one item, if there is vis for it.
    Done,
}

/// What the heart keeps besides its stacks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Furnace {
    /// The ticks left.
    cook_time: i32,
}

impl Furnace {
    /// Runs one tick. The next item starts in the tick after [`Step::Done`], so each takes one more tick than
    /// its cook time.
    pub fn tick(&mut self) -> Step {
        if self.cook_time <= 0 {
            return Step::Idle;
        }
        self.cook_time -= 1;
        if self.cook_time == 0 {
            Step::Done
        } else {
            Step::Cooking
        }
    }

    /// Starts an item. Bellows placed or broken later count from the next one.
    pub fn start(&mut self, bellows: u32) {
        self.cook_time = cook_time(bellows);
    }
}

fn cook_time(bellows: u32) -> i32 {
    80 - 20 * bellows.min(MOST_BELLOWS) as i32
}

/// The bellows that count: two blocks out on the four sides, whichever way they look.
pub fn bellows_around(is_bellows: impl Fn([i32; 3]) -> bool, pos: [i32; 3]) -> u32 {
    let sides = Facing::ALL.into_iter();
    let found = sides.filter(|side| is_bellows(side.from(pos, 2))).count() as u32;
    found.min(MOST_BELLOWS)
}

/// The side the bars are on; south if there are none.
pub fn front(is_bars: impl Fn([i32; 3]) -> bool, pos: [i32; 3]) -> Facing {
    [Facing::West, Facing::East, Facing::North]
        .into_iter()
        .find(|side| is_bars(side.from(pos, 1)))
        .unwrap_or(Facing::South)
}

/// The slot a whole stack goes to: the first that is empty or holds the same with room for all of it.
pub fn place(held: &[Option<Held>], count: u32, max: u32) -> Option<usize> {
    held.iter().position(|slot| match slot {
        None => true,
        Some(held) => held.alike && held.count + count <= max,
    })
}

/// What a part turns back into (`BlockArcaneFurnace#a:160-162`); none for the heart, which leaves nothing.
pub fn restored(part: &str) -> Option<&'static str> {
    match part {
        HEART => None,
        BARS => Some("minecraft:iron_bars"),
        "1" | "3" | "7" | "9" => Some("minecraft:nether_bricks"),
        _ => Some("minecraft:obsidian"),
    }
}

/// The 3x3x3 places around and at `pos`, from below.
pub fn around([x, y, z]: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (y - 1..=y + 1).flat_map(move |y| {
        (x - 1..=x + 1).flat_map(move |x| (z - 1..=z + 1).map(move |z| [x, y, z]))
    })
}

/// Whether the heart at `pos` misses a part (`BlockArcaneFurnace#a:116-133`). As in the original it does not look
/// at the place south of it nor at the one above that.
pub fn misses_part(is_part: impl Fn([i32; 3]) -> bool, pos: [i32; 3]) -> bool {
    let [x, y, z] = pos;
    around(pos)
        .filter(|at| !(at[0] == x && at[1] >= y && at[2] >= z))
        .any(|at| !is_part(at))
}

/// Where the blaze rises when the heart goes.
pub fn blaze([x, y, z]: [i32; 3]) -> [f64; 3] {
    [f64::from(x) + 0.5, f64::from(y) + 1.0, f64::from(z) + 0.5]
}

/// The box in which the lava touches things.
pub fn touch_box(pos: [i32; 3]) -> [[f64; 3]; 2] {
    let low = pos.map(f64::from);
    [low.map(|at| at + 0.001), low.map(|at| at + 0.999)]
}

/// The speed of an item in the lava: it sinks slowly and drifts from the edge to the middle.
pub fn sink(at: [f64; 3], velocity: [f64; 3], pos: [i32; 3]) -> [f64; 3] {
    let drift = |axis: usize| {
        let inside = at[axis] - f64::from(pos[axis]);
        let push = if inside < 0.3 {
            1.0e-4
        } else if inside > 0.7 {
            -1.0e-4
        } else {
            0.0
        };
        velocity[axis] + push
    };
    [drift(0), SINKING, drift(2)]
}

/// Where the results and the xp come out: just past the bars.
pub fn mouth(pos: [i32; 3], front: Facing) -> [f64; 3] {
    let [x, y, z] = pos.map(f64::from);
    let [dx, _, dz] = front.step().map(f64::from);
    [x + 0.5 + dx * 1.2, y + 0.4, z + 0.5 + dz * 1.2]
}

/// Where the sparks appear: in the bars.
pub fn sparks(pos: [i32; 3], front: Facing) -> [f64; 3] {
    let [x, y, z] = pos.map(f64::from);
    let [dx, _, dz] = front.step().map(f64::from);
    [x + 0.5 + dx, y + 0.3, z + 0.5 + dz]
}

/// Where one spark starts and its speed, from nine draws of 0 to 1 (`ClientProxy#furnaceLavaFx`): away from
/// the heart, and a little to both sides and up.
pub fn spark(pos: [i32; 3], front: Facing, d: [f32; 9]) -> ([f64; 3], [f64; 3]) {
    let [x, y, z] = sparks(pos, front);
    let off = |a: f32, b: f32| f64::from((a - b) * 0.3);
    let along = |step: i32, a: f32, b: f32| {
        let way = match step {
            0 => (a - b) * 0.5,
            _ => step as f32 * a,
        };
        f64::from(0.15 * way)
    };
    let [dx, _, dz] = front.step();
    (
        [x + off(d[0], d[1]), y, z + off(d[2], d[3])],
        [
            along(dx, d[4], d[5]),
            f64::from(0.2 * d[8]),
            along(dz, d[6], d[7]),
        ],
    )
}

/// The speed of what is thrown out, from two draws of 0 to 1 for how far it strays.
pub fn throw(front: Facing, spread: f64, a: f32, b: f32) -> [f64; 3] {
    let astray = f64::from(a - b) * spread;
    let along = |step: i32| match step {
        0 => astray,
        _ => f64::from(step) * 0.13,
    };
    let [dx, _, dz] = front.step();
    [along(dx), 0.0, along(dz)]
}

/// The points of a smelt that makes `count` items, from a draw of 0 to 1 for the fraction. As in the original
/// a recipe worth 1 or more gives one point an item, not its worth.
pub fn points(count: u32, worth: f32, draw: f32) -> u32 {
    if worth <= 0.0 {
        return 0;
    }
    if worth >= 1.0 {
        return count;
    }
    let total = count as f32 * worth;
    let whole = total.floor();
    whole as u32 + u32::from(draw < total - whole)
}

/// Splits points into orbs, the largest first (`EntityXPOrb.getXPSplit`).
pub fn orbs(mut points: u32) -> Vec<u32> {
    const SIZES: [u32; 11] = [2477, 1237, 617, 307, 149, 73, 37, 17, 7, 3, 1];
    let mut orbs = Vec::new();
    for size in SIZES {
        while points >= size {
            orbs.push(size);
            points -= size;
        }
    }
    orbs
}

/// One smelt in this many gives flux.
pub fn flux_odds(bellows: u32) -> i32 {
    15 + 5 * bellows.min(MOST_BELLOWS) as i32
}

/// The flux it gives, from a coin flip.
pub fn flux(heads: bool) -> Aspect {
    if heads { Aspect::Fire } else { Aspect::Evil }
}

/// Where one puff of the smoke above the lava appears, from three draws of 0 to 1.
pub fn smoke(pos: [i32; 3], [a, b, c]: [f32; 3]) -> [f64; 3] {
    let [x, y, z] = pos.map(f64::from);
    let [a, b, c] = [a, b, c].map(f64::from);
    [x + a, y + 1.0 + b * 0.5, z + c]
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [10, 64, -5];

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-6)
    }

    /// The ticks from one finished item to the next, in a furnace that never runs out.
    fn ticks_an_item(bellows: u32) -> i32 {
        let mut furnace = Furnace::default();
        let mut done = Vec::new();
        for tick in 0..400 {
            match furnace.tick() {
                Step::Idle => furnace.start(bellows),
                Step::Cooking => {}
                Step::Done => done.push(tick),
            }
        }
        done[1] - done[0]
    }

    #[test]
    fn an_item_takes_80_ticks_and_20_less_per_bellows_up_to_three() {
        assert_eq!([0, 1, 2, 3, 4].map(cook_time), [80, 60, 40, 20, 20]);
        // And the tick that starts the next.
        assert_eq!([0, 1, 2, 3, 4].map(ticks_an_item), [81, 61, 41, 21, 21]);
    }

    #[test]
    fn an_idle_furnace_stays_idle_until_it_is_started() {
        let mut furnace = Furnace::default();
        assert_eq!(furnace.tick(), Step::Idle);
        assert_eq!(furnace, Furnace::default());
        furnace.start(3);
        for _ in 0..19 {
            assert_eq!(furnace.tick(), Step::Cooking);
        }
        assert_eq!(furnace.tick(), Step::Done);
        assert_eq!(furnace.tick(), Step::Idle);
    }

    #[test]
    fn the_time_already_cooked_is_saved() {
        let mut furnace = Furnace::default();
        furnace.start(0);
        for _ in 0..30 {
            furnace.tick();
        }
        let saved = serde_json::to_string(&furnace).unwrap();
        let mut back: Furnace = serde_json::from_str(&saved).unwrap();
        assert_eq!(back, furnace);
        let left = (1..).find(|_| back.tick() == Step::Done);
        assert_eq!(left, Some(50));
    }

    #[test]
    fn bellows_count_two_blocks_out_and_the_fourth_adds_nothing() {
        let [x, y, z] = POS;
        let all = [[x, y, z - 2], [x, y, z + 2], [x - 2, y, z], [x + 2, y, z]];
        for count in 0..=4 {
            let there = &all[..count];
            let found = bellows_around(|at| there.contains(&at), POS);
            assert_eq!(found as usize, count.min(3));
        }
        assert_eq!(bellows_around(|at| at == [x + 1, y, z], POS), 0);
        assert_eq!(bellows_around(|at| at == [x + 2, y + 1, z], POS), 0);
    }

    #[test]
    fn the_front_is_where_the_bars_are() {
        for side in Facing::ALL {
            assert_eq!(front(|at| at == side.from(POS, 1), POS), side);
        }
        assert_eq!(front(|_| false, POS), Facing::South);
        assert_eq!(front(|_| true, POS), Facing::West);
    }

    #[test]
    fn parts_turn_back_into_what_they_were_made_of() {
        use crate::items::wand_structures::furnace_parts;
        let mut counts = std::collections::BTreeMap::new();
        for (_, state) in furnace_parts([0, 0, 0], Facing::West) {
            let part = state.split("part=").nth(1).unwrap();
            let part = part.split(',').next().unwrap();
            *counts.entry(restored(part)).or_insert(0) += 1;
        }
        let expected = [
            (None, 1),
            (Some("minecraft:iron_bars"), 1),
            (Some("minecraft:nether_bricks"), 12),
            (Some("minecraft:obsidian"), 12),
        ];
        assert_eq!(counts.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    fn a_heart_misses_any_part_but_the_two_in_the_south() {
        let [x, y, z] = POS;
        let open = [x, y + 1, z];
        assert_eq!(around(POS).count(), 27);
        assert!(!misses_part(|at| at != open, POS));
        for gone in around(POS).filter(|at| *at != open && *at != POS) {
            let unseen = [[x, y, z + 1], [x, y + 1, z + 1]].contains(&gone);
            let misses = misses_part(|at| at != open && at != gone, POS);
            assert_eq!(misses, !unseen, "{gone:?}");
        }
    }

    #[test]
    fn a_stack_goes_whole_into_the_first_slot_with_room() {
        let alike = |count| Some(Held { alike: true, count });
        let other = Some(Held {
            alike: false,
            count: 1,
        });
        assert_eq!(place(&[None, None], 64, 64), Some(0));
        assert_eq!(place(&[other, alike(60), None], 4, 64), Some(1));
        // It is not split.
        assert_eq!(place(&[other, alike(60), None], 5, 64), Some(2));
        // An empty slot before it comes first.
        assert_eq!(place(&[None, alike(1)], 1, 64), Some(0));
    }

    #[test]
    fn a_full_furnace_leaves_the_33rd_stack() {
        let sword = Some(Held {
            alike: true,
            count: 1,
        });
        let mut held = vec![sword; SLOTS];
        assert_eq!(place(&held, 1, 1), None);
        held[7] = None;
        assert_eq!(place(&held, 1, 1), Some(7));
    }

    #[test]
    fn an_item_sinks_and_drifts_to_the_middle() {
        let at = |x: f64, z: f64| [10.0 + x, 64.5, -5.0 + z];
        let still = [0.0, -0.5, 0.0];
        assert!(close(sink(at(0.5, 0.5), still, POS), [0.0, 0.025, 0.0]));
        let corner = sink(at(0.1, 0.9), still, POS);
        assert!(close(corner, [1.0e-4, 0.025, -1.0e-4]));
    }

    #[test]
    fn results_fly_out_of_the_front() {
        assert!(close(mouth(POS, Facing::West), [9.3, 64.4, -4.5]));
        assert!(close(mouth(POS, Facing::South), [10.5, 64.4, -3.3]));
        assert!(close(sparks(POS, Facing::East), [11.5, 64.3, -4.5]));

        let west = throw(Facing::West, ITEM_SPREAD, 1.0, 0.0);
        assert!(close(west, [-0.13, 0.0, 0.03]));
        let north = throw(Facing::North, ORB_SPREAD, 0.0, 1.0);
        assert!(close(north, [-0.025, 0.0, -0.13]));
    }

    #[test]
    fn sparks_fly_away_from_the_heart() {
        let (at, speed) = spark(POS, Facing::West, [0.0; 9]);
        assert!(close(at, sparks(POS, Facing::West)));
        assert!(close(speed, [0.0; 3]));
        let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1.0e-6);
        let most = [1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0];
        let (at, speed) = spark(POS, Facing::West, most);
        assert!(near(at, [9.8, 64.3, -4.8]), "{at:?}");
        assert!(near(speed, [-0.15, 0.2, 0.075]), "{speed:?}");
        let (_, speed) = spark(POS, Facing::South, most);
        assert!(near(speed, [0.075, 0.2, 0.15]), "{speed:?}");
    }

    #[test]
    fn points_follow_the_recipe() {
        assert_eq!(points(1, 0.0, 0.0), 0);
        // Iron: 0.7.
        assert_eq!(points(1, 0.7, 0.69), 1);
        assert_eq!(points(1, 0.7, 0.71), 0);
        assert_eq!(points(4, 0.35, 0.3), 2);
        assert_eq!(points(4, 0.35, 0.5), 1);
        assert_eq!(points(2, 0.5, 0.0), 1);
        // Gold: 1 each. Worth 2, it still gives 1.
        assert_eq!(points(1, 1.0, 0.99), 1);
        assert_eq!(points(1, 2.0, 0.0), 1);
    }

    #[test]
    fn points_split_into_orbs() {
        assert!(orbs(0).is_empty());
        assert_eq!(orbs(1), [1]);
        assert_eq!(orbs(5), [3, 1, 1]);
        assert_eq!(orbs(64), [37, 17, 7, 3]);
    }

    #[test]
    fn flux_is_rarer_with_bellows() {
        assert_eq!([0, 1, 2, 3].map(flux_odds), [15, 20, 25, 30]);
        assert_eq!([true, false].map(flux), [Aspect::Fire, Aspect::Evil]);
    }

    #[test]
    fn sounds_and_smoke_stay_in_their_range() {
        assert_eq!(fizz_pitch(0.5, 0.5), 2.6);
        assert!((fizz_pitch(1.0, 0.0) - 3.4).abs() < 1.0e-6);
        assert_eq!(pop_sound(0.0, 0.0), (0.1, 0.9));
        assert!(close(smoke(POS, [0.0; 3]), [10.0, 65.0, -5.0]));
        assert!(close(smoke(POS, [1.0; 3]), [11.0, 65.5, -4.0]));
    }
}
