//! The brain in a jar: the xp it draws in, eats and gives back, and how the brain and its jar move on a client.

use std::f32::consts::{PI, TAU};
use std::sync::{Mutex, PoisonError};

pub const BLOCK: &str = "thaumrust_3:brain_in_a_jar";
pub const ORB: &str = "minecraft:experience_orb";

/// It neither draws nor eats orbs from here on.
pub const FULL: i32 = 1000;
/// How long a click keeps it from eating, in ticks.
pub const CLICK_DELAY: i32 = 40;
/// One click gives less than this.
const CLICK_BOUND: i32 = 64;
/// It looks for orbs and players this far around.
pub const REACH: f64 = 6.0;
/// Its pull fades to nothing at this distance.
const PULL_RANGE: f64 = 7.0;
const PULL: [f64; 3] = [0.15, 0.33, 0.15];
/// The original measures to the middle of an orb; the engine places orbs by their underside.
const ORB_MIDDLE: f64 = 0.25;

pub const EAT_SOUND: &str = "minecraft:entity.generic.eat";
pub const EAT_VOLUME: f32 = 0.1;
pub const JAR_SOUND: &str = "thaumrust_3:jar";
pub const CLICK_VOLUME: f32 = 0.2;

/// What the server knows of one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Brain {
    pub xp: i32,
    /// Ticks until it eats again. Not saved.
    pub delay: i32,
}

impl Brain {
    /// A click: the xp it gives back. `below` draws from 0 to its bound - 1.
    pub fn click(&mut self, below: impl FnOnce(i32) -> i32) -> i32 {
        self.delay = CLICK_DELAY;
        let given = below((self.xp + 1).clamp(1, CLICK_BOUND));
        self.xp -= given;
        given
    }

    /// The start of its tick: a last meal may have been too large.
    pub fn cap(&mut self) {
        self.xp = self.xp.min(FULL);
    }

    pub fn is_full(&self) -> bool {
        self.xp >= FULL
    }

    pub fn draws(&self) -> bool {
        !self.is_full() && self.delay == 0
    }

    /// Whether it eats what touches it in this tick; otherwise its delay runs on.
    pub fn eats(&mut self) -> bool {
        if self.delay > 0 {
            self.delay -= 1;
            return false;
        }
        !self.is_full()
    }

    /// One orb of the engine can stand for several alike.
    pub fn eat(&mut self, value: i32, count: i32) {
        let meal = value.max(0).saturating_mul(count.max(1));
        self.xp = self.xp.saturating_add(meal);
    }
}

/// The corners of the block's cell: it eats each orb that touches it.
pub fn cell(pos: [i32; 3]) -> [[f64; 3]; 2] {
    let low = pos.map(f64::from);
    [low, low.map(|at| at + 1.0)]
}

/// The corners of the space it looks for orbs in.
pub fn reach(pos: [i32; 3]) -> [[f64; 3]; 2] {
    let [low, high] = cell(pos);
    [low.map(|at| at - REACH), high.map(|at| at + REACH)]
}

/// From an orb at `orb` to the middle of the jar.
fn way(pos: [i32; 3], [x, y, z]: [f64; 3]) -> [f64; 3] {
    let orb = [x, y + ORB_MIDDLE, z];
    std::array::from_fn(|i| f64::from(pos[i]) + 0.5 - orb[i])
}

fn square(v: [f64; 3]) -> f64 {
    v.iter().map(|c| c * c).sum()
}

/// The orb nearest to the jar; the first of those equally near.
pub fn closest<T>(
    pos: [i32; 3],
    orbs: impl IntoIterator<Item = (T, [f64; 3])>,
) -> Option<(T, [f64; 3])> {
    let far = |at| square(way(pos, at));
    orbs.into_iter()
        .min_by(|(_, a), (_, b)| far(*a).total_cmp(&far(*b)))
}

/// What the pull adds to the speed of an orb at `orb`.
pub fn pull(pos: [i32; 3], orb: [f64; 3]) -> Option<[f64; 3]> {
    let way = way(pos, orb).map(|c| c / PULL_RANGE);
    let distance = square(way).sqrt();
    let strength = 1.0 - distance;
    // Right in the middle there is no direction.
    if strength <= 0.0 || distance == 0.0 {
        return None;
    }
    Some(std::array::from_fn(|i| {
        way[i] / distance * strength * strength * PULL[i]
    }))
}

/// Where a click's xp appears.
pub fn click_at(pos: [i32; 3]) -> [f64; 3] {
    let [x, y, z] = pos.map(|at| f64::from(at) + 0.5);
    [x, y - ORB_MIDDLE, z]
}

/// From two draws of 0 to 1.
pub fn eat_pitch(a: f32, b: f32) -> f32 {
    (a - b) * 0.2 + 1.0
}

// What a client shows.

/// A sound of the jar on a client.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Noise {
    pub name: &'static str,
    pub volume: f32,
    /// Lowest pitch, and how much a draw of 0 to 1 adds.
    pub pitch: [f32; 2],
}

const SIGH: Noise = Noise {
    name: "thaumrust_3:brain",
    volume: 0.25,
    pitch: [0.8, 0.4],
};
const TWITCH: Noise = Noise {
    name: JAR_SOUND,
    volume: 0.1,
    pitch: [1.0, 0.0],
};

/// What the brain looks at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sees {
    Nothing,
    Orb([f64; 3]),
    Player([f64; 3]),
}

/// How one stands on a client.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The last xp the server told of.
    pub xp: i32,
    /// Where the brain looks, and where it looked a tick ago: radians from +x to +z.
    turn: f32,
    turn_before: f32,
    /// Where it wants to look.
    aim: f32,
    /// The jar's tilt in degrees: `wobblex`, `wobblez`.
    wobble: [i32; 2],
    /// Ticks left of a fit of twitches.
    fit: i32,
    /// Ticks until it may sigh.
    quiet: i32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            xp: 0,
            turn: 0.0,
            turn_before: 0.0,
            aim: 0.0,
            wobble: [0; 2],
            fit: 0,
            quiet: 30,
        }
    }
}

/// Into -π..π.
fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

impl Look {
    /// One tick. `below` draws from 0 to its bound - 1. The sounds it makes: a twitch of the jar, a sigh.
    pub fn tick(
        &mut self,
        pos: [i32; 3],
        sees: Sees,
        mut below: impl FnMut(i32) -> i32,
    ) -> [Option<Noise>; 2] {
        let twitch = self.twitch(&mut below).then_some(TWITCH);

        self.quiet = (self.quiet - 1).max(0);
        let mut sigh = None;
        if matches!(sees, Sees::Player(_)) && self.quiet == 0 {
            sigh = Some(SIGH);
            // 5 to 30 seconds.
            self.quiet = 100 + below(500);
        }

        self.turn_before = self.turn;
        self.aim = match sees {
            Sees::Nothing => wrap(self.aim + 0.01),
            Sees::Orb([x, _, z]) | Sees::Player([x, _, z]) => {
                let dx = x - (f64::from(pos[0]) + 0.5);
                let dz = z - (f64::from(pos[2]) + 0.5);
                dz.atan2(dx) as f32
            }
        };
        self.turn = wrap(self.turn);
        self.turn += wrap(self.aim - self.turn) * 0.04;
        [twitch, sigh]
    }

    /// The jar's own movement; true when a new wobble starts.
    fn twitch(&mut self, below: &mut impl FnMut(i32) -> i32) -> bool {
        if self.fit == 0 && below(2000) == 0 {
            self.fit = 5 + below(50);
        }
        let mut starts = false;
        if self.fit > 0 {
            self.fit -= 1;
            if self.wobble == [0; 2] {
                starts = true;
                let side = below(4);
                let tilt = 2 + below(5);
                self.tilt(side, tilt);
            }
        }
        self.wobble = self.wobble.map(|tilt| tilt - tilt.signum());
        starts
    }

    /// `side`: 0 and 1 are z, forth and back; 2 and 3 are x.
    fn tilt(&mut self, side: i32, by: i32) {
        match side {
            0 => self.wobble[1] = by,
            1 => self.wobble[1] = -by,
            2 => self.wobble[0] = by,
            _ => self.wobble[0] = -by,
        }
    }

    /// A click on the side that points along `face`; on the top or bottom a drawn side counts.
    pub fn clicked(&mut self, face: [i32; 3], below: impl FnOnce(i32) -> i32) {
        let side = match face {
            [_, _, -1] => 0,
            [_, _, 1] => 1,
            [-1, _, _] => 2,
            [1, _, _] => 3,
            _ => below(4),
        };
        self.tilt(side, 5);
    }

    /// The brain's turn in radians at a moment between two ticks.
    pub fn turn(&self, partial: f32) -> f32 {
        self.turn_before + wrap(self.turn - self.turn_before) * partial
    }

    /// The jar's tilt in degrees: `wobblex` (the original turns it around z), `wobblez` (around x).
    pub fn wobble(&self) -> [f32; 2] {
        self.wobble.map(|tilt| tilt as f32)
    }
}

/// The jars a client shows, by place. `O` tells one jar from a later one at the same place.
pub struct Looks<K, O>(Mutex<Vec<(K, O, Look)>>);

impl<K, O> Default for Looks<K, O> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, O> Looks<K, O> {
    pub const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }
}

impl<K: PartialEq, O: PartialEq> Looks<K, O> {
    /// Runs `f` on the jar at `key`. A new one takes the place of those no longer `alive`.
    pub fn edit<R>(
        &self,
        key: K,
        owner: O,
        alive: impl Fn(&O) -> bool,
        f: impl FnOnce(&mut Look) -> R,
    ) -> R {
        let mut looks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = looks.iter().position(|(k, o, _)| *k == key && *o == owner);
        let at = kept.unwrap_or_else(|| {
            looks.retain(|(k, o, _)| *k != key && alive(o));
            looks.push((key, owner, Look::default()));
            looks.len() - 1
        });
        f(&mut looks[at].2)
    }

    /// How the jar at `key` stands: for the renderer.
    pub fn get(&self, key: &K) -> Look {
        let looks = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let look = looks.iter().find(|(k, _, _)| k == key);
        look.map_or_else(Look::default, |(_, _, look)| *look)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: [i32; 3] = [10, 64, -3];
    /// An orb here has its middle in the middle of the jar.
    const MIDDLE: [f64; 3] = [10.5, 64.25, -2.5];

    fn beside(x: f64, y: f64, z: f64) -> [f64; 3] {
        [MIDDLE[0] + x, MIDDLE[1] + y, MIDDLE[2] + z]
    }

    fn brain(xp: i32) -> Brain {
        Brain { xp, delay: 0 }
    }

    #[test]
    fn a_click_draws_below_64_or_all_it_has() {
        for (xp, bound) in [(0, 1), (5, 6), (62, 63), (63, 64), (1000, 64)] {
            let mut jar = brain(xp);
            let given = jar.click(|asked| {
                assert_eq!(asked, bound);
                asked - 1
            });
            assert_eq!(given, bound - 1);
            assert_eq!(jar.xp, xp - given);
            assert_eq!(jar.delay, 40);
        }
    }

    #[test]
    fn a_click_stops_drawing_and_eating_for_40_ticks() {
        let mut jar = brain(0);
        jar.click(|_| 0);
        for _ in 0..40 {
            assert!(!jar.draws());
            assert!(!jar.eats());
        }
        assert!(jar.draws());
        assert!(jar.eats());
    }

    #[test]
    fn it_is_full_at_1000_and_loses_what_is_above() {
        let mut jar = brain(999);
        assert!(jar.draws() && jar.eats());
        jar.eat(7, 3);
        jar.eat(10, 0);
        assert_eq!(jar.xp, 1030);
        jar.cap();
        assert_eq!(jar.xp, 1000);
        assert!(!jar.draws() && !jar.eats());
    }

    #[test]
    fn the_pull_is_squared_and_stronger_upwards() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} {b}");
        let half = 0.5 * 0.5;
        let [x, y, z] = pull(POS, beside(-3.5, 0.0, 0.0)).unwrap();
        near(x, half * 0.15);
        near(y, 0.0);
        near(z, 0.0);
        near(pull(POS, beside(0.0, -3.5, 0.0)).unwrap()[1], half * 0.33);
        near(pull(POS, beside(0.0, 0.0, 3.5)).unwrap()[2], -half * 0.15);
        assert!(pull(POS, beside(6.99, 0.0, 0.0)).is_some());
        assert_eq!(pull(POS, beside(7.0, 0.0, 0.0)), None);
        assert_eq!(pull(POS, MIDDLE), None);
    }

    #[test]
    fn only_the_closest_orb_is_drawn() {
        let orbs = [
            ('a', beside(3.0, 0.0, 0.0)),
            ('b', beside(0.0, -2.0, 0.0)),
            ('c', beside(0.0, 0.0, 2.0)),
        ];
        assert_eq!(closest(POS, orbs).map(|(orb, _)| orb), Some('b'));
        assert_eq!(closest::<char>(POS, []), None);
        assert_eq!(reach(POS), [[4.0, 58.0, -9.0], [17.0, 71.0, 4.0]]);
    }

    #[test]
    fn the_eating_sound_varies_around_1() {
        for (a, b, pitch) in [(0.5, 0.5, 1.0), (1.0, 0.0, 1.2), (0.0, 1.0, 0.8)] {
            assert!((eat_pitch(a, b) - pitch).abs() < 1e-6);
        }
    }

    /// Never a fit: that needs a draw of 0 in 2000.
    fn calm(bound: i32) -> i32 {
        bound - 1
    }

    #[test]
    fn the_brain_turns_to_what_it_sees_by_the_short_way() {
        let mut look = Look::default();
        // To +z: a quarter turn.
        let sees = Sees::Orb([10.5, 0.0, 5.0]);
        look.tick(POS, sees, calm);
        assert!((look.turn(1.0) - PI / 2.0 * 0.04).abs() < 1e-6);
        assert!(look.turn(0.0).abs() < 1e-6);
        for _ in 0..400 {
            look.tick(POS, sees, calm);
        }
        assert!((look.turn(1.0) - PI / 2.0).abs() < 1e-3);
        // From just under a half turn to just over it.
        let mut look = Look {
            turn: 3.1,
            ..Look::default()
        };
        look.tick(POS, Sees::Player([0.5, 0.0, -2.51]), calm);
        assert!(look.turn(1.0) > 3.1);
        // With nothing to see it turns slowly on.
        let mut look = Look::default();
        for _ in 0..100 {
            look.tick(POS, Sees::Nothing, calm);
        }
        assert!((look.aim - 1.0).abs() < 1e-3);
        assert!(look.turn(1.0) > 0.0);
    }

    #[test]
    fn it_sighs_at_a_player_every_5_to_30_seconds() {
        let player = Sees::Player([12.0, 64.0, 0.0]);
        for (draw, pause) in [(0, 100), (499, 599)] {
            let mut look = Look::default();
            let mut sighs = Vec::new();
            for tick in 1..=800 {
                let below = |bound| if bound == 500 { draw } else { bound - 1 };
                if let [_, Some(sigh)] = look.tick(POS, player, below) {
                    assert_eq!(sigh, SIGH);
                    sighs.push(tick);
                }
            }
            assert_eq!(sighs[..2], [30, 30 + pause]);
        }
        let mut look = Look::default();
        for sees in [Sees::Nothing, Sees::Orb([0.0; 3])] {
            for _ in 0..100 {
                assert_eq!(look.tick(POS, sees, calm), [None, None]);
            }
        }
    }

    #[test]
    fn a_click_tilts_the_jar_and_it_comes_to_rest() {
        let sides = [
            ([0, 0, -1], [0.0, 5.0]),
            ([0, 0, 1], [0.0, -5.0]),
            ([-1, 0, 0], [5.0, 0.0]),
            ([1, 0, 0], [-5.0, 0.0]),
            ([0, 1, 0], [5.0, 0.0]),
        ];
        for (face, tilt) in sides {
            let mut look = Look::default();
            look.clicked(face, |_| 2);
            assert_eq!(look.wobble(), tilt);
            for _ in 0..5 {
                assert_ne!(look.wobble(), [0.0; 2]);
                look.tick(POS, Sees::Nothing, calm);
            }
            assert_eq!(look.wobble(), [0.0; 2]);
        }
    }

    #[test]
    fn a_fit_twitches_until_it_is_over() {
        let mut look = Look::default();
        // One fit of 5 ticks, each tilt 2.
        let mut first = true;
        let mut below = |bound| match bound {
            2000 if std::mem::take(&mut first) => 0,
            2000 => 1,
            _ => 0,
        };
        let heard: Vec<bool> = (0..8)
            .map(|_| look.tick(POS, Sees::Nothing, &mut below)[0].is_some())
            .collect();
        let expected = [true, false, true, false, true, false, false, false];
        assert_eq!(heard, expected);
        assert_eq!(look.wobble(), [0.0; 2]);
    }

    #[test]
    fn a_new_jar_at_the_same_place_starts_anew_and_the_gone_are_forgotten() {
        let looks = Looks::new();
        looks.edit(1, 'a', |_| true, |look| look.xp = 9);
        looks.edit(2, 'b', |_| true, |look| look.xp = 8);
        assert_eq!(looks.get(&1).xp, 9);
        assert_eq!(looks.edit(1, 'c', |of| *of != 'b', |look| look.xp), 0);
        assert_eq!(looks.get(&2), Look::default());
        assert_eq!(looks.0.lock().unwrap().len(), 1);
    }
}
