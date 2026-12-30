//! The cartographer (`EntityCartographer`, `EntityAssistant`, `EntitySmoothMove`): how it flies
//! beside its owner, and what a click on it does.

/// Its width and its height.
pub const SIZE: f64 = 0.2;
/// The eyes of a player over his feet. The original's server knows only this, also of one who
/// sneaks.
pub const EYES: f64 = 1.62;
/// Where it appears, from the feet of its owner.
pub const APPEARS: [f64; 3] = [1.0, EYES, 0.0];
/// A click counts from less than this far away, from the player's feet.
const REACH: f64 = 3.0;
/// How far over itself it leaves its item.
pub const DROP: f32 = 0.5;
/// Ticks for which it stays on one side of its owner while it maps, less one.
const MOVE_DELAY: i32 = 35;

// ---- flying ----------------------------------------------------------------

/// What `MoveSmoother` is made with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Smoother {
    /// The part of the way that is made in a tick.
    damp: f64,
    /// The longest way that counts.
    cutoff: f64,
    /// From this distance on it jumps.
    panic: f64,
    /// Nearer than this it is there.
    least: f64,
}

/// The server's, which moves the entity.
pub const SERVER: Smoother = Smoother {
    damp: 0.5,
    cutoff: 5.0,
    panic: 128.0,
    least: 0.01,
};
/// The client's, for the place where it is drawn: it follows the one the server tells.
pub const CLIENT: Smoother = Smoother {
    damp: 0.25,
    cutoff: 1.0,
    panic: 8.0,
    least: 0.01,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Straight to the target, through everything.
    Jump,
    /// So far, or until a wall.
    Move([f64; 3]),
}

impl Smoother {
    pub fn step(&self, from: [f64; 3], target: [f64; 3]) -> Step {
        let way: [f64; 3] = std::array::from_fn(|i| target[i] - from[i]);
        let length = way.iter().map(|part| part * part).sum::<f64>().sqrt();
        if !(self.least..=self.panic).contains(&length) {
            return Step::Jump;
        }
        let part = if length > self.cutoff {
            self.cutoff / length * self.damp
        } else {
            self.damp
        };
        Step::Move(way.map(|along| along * part))
    }
}

/// Whether the way to `target` is so short that nothing can stand in it.
pub fn near(from: [f64; 3], target: [f64; 3]) -> bool {
    from.iter().zip(target).all(|(a, b)| (a - b).abs() < 1.0)
}

/// On which side of its owner it flies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Course {
    until_move: i32,
    turn: f32,
}

impl Default for Course {
    fn default() -> Self {
        Self {
            until_move: MOVE_DELAY,
            turn: 0.0,
        }
    }
}

impl Course {
    /// One tick; gives the way from the owner's eyes. `random` is from 0 to 1.
    pub fn tick(
        &mut self,
        mapping: bool,
        owner_yaw: f32,
        random: impl FnOnce() -> f32,
    ) -> [f64; 3] {
        if !mapping {
            // In front of him, whichever way he looks.
            return aside(owner_yaw.to_radians());
        }
        let is_due = self.until_move <= 0;
        self.until_move -= 1;
        if is_due {
            self.until_move = MOVE_DELAY;
            self.turn = std::f32::consts::TAU * random();
        }
        aside(self.turn)
    }
}

fn aside(yaw: f32) -> [f64; 3] {
    let (sin, cos) = (-yaw).sin_cos();
    [sin.into(), 0.0, cos.into()]
}

/// The place beside an owner.
pub fn target(owner: [f64; 3], aside: [f64; 3]) -> [f64; 3] {
    let [x, y, z] = std::array::from_fn(|i| owner[i] + aside[i]);
    [x, y + EYES, z]
}

/// The block a map begins at: that of the cartographer, rounded to 0 as the original does. The
/// chunk is another one than its own just below 0.
pub fn block(at: [f64; 3]) -> [i32; 2] {
    [at[0] as i32, at[2] as i32]
}

// ---- a click ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Nothing,
    /// An empty map or a height map.
    Map,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    /// Nothing of the cartographer's.
    Nothing,
    /// Its map goes to the hand.
    TakeMap,
    /// One map of the hand goes to it, and it begins.
    GiveMap,
}

pub fn click(sneaks: bool, from: [f64; 3], at: [f64; 3], held: Held, has_map: bool) -> Click {
    let distance: f64 = from.iter().zip(at).map(|(a, b)| (a - b).powi(2)).sum();
    if !sneaks || distance >= REACH * REACH {
        return Click::Nothing;
    }
    match (held, has_map) {
        (Held::Nothing, true) => Click::TakeMap,
        (Held::Map, false) => Click::GiveMap,
        _ => Click::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
    }

    #[test]
    fn it_makes_half_of_the_way_and_at_most_two_blocks_and_a_half() {
        assert_eq!(
            SERVER.step([0.0; 3], [2.0, 0.0, -1.0]),
            Step::Move([1.0, 0.0, -0.5])
        );
        let Step::Move(far) = SERVER.step([0.0; 3], [0.0, 100.0, 0.0]) else {
            panic!("it jumps");
        };
        assert!(is(far, [0.0, 2.5, 0.0]));
        assert_eq!(
            CLIENT.step([0.0; 3], [0.0, 4.0, 0.0]),
            Step::Move([0.0, 0.25, 0.0])
        );
    }

    #[test]
    fn it_jumps_when_it_is_far_or_there() {
        let from = [0.0; 3];
        assert_eq!(SERVER.step(from, [128.1, 0.0, 0.0]), Step::Jump);
        assert_ne!(SERVER.step(from, [128.0, 0.0, 0.0]), Step::Jump);
        assert_eq!(SERVER.step(from, [0.009, 0.0, 0.0]), Step::Jump);
        assert_eq!(CLIENT.step(from, [0.0, 0.0, 8.1]), Step::Jump);
    }

    #[test]
    fn it_flies_in_front_of_its_owner() {
        let mut course = Course::default();
        let mut at = |yaw| target([10.0, 64.0, 5.0], course.tick(false, yaw, || 0.5));
        assert!(is(at(0.0), [10.0, 65.62, 6.0]));
        assert!(is(at(90.0), [9.0, 65.62, 5.0]));
        assert!(is(at(180.0), [10.0, 65.62, 4.0]));
    }

    #[test]
    fn while_it_maps_it_turns_every_36_ticks() {
        let mut course = Course::default();
        let sides: Vec<_> = (0..72)
            .map(|i| course.tick(true, 90.0, || i as f32 / 100.0))
            .collect();
        assert!(sides[..35].iter().all(|side| is(*side, [0.0, 0.0, 1.0])));
        assert!(!is(sides[35], sides[34]));
        assert!(sides[35..71].iter().all(|side| *side == sides[35]));
        assert_ne!(sides[71], sides[35]);
    }

    #[test]
    fn a_click_moves_the_map() {
        let (from, near, far) = ([0.0; 3], [1.0, 1.62, 0.0], [3.0, 0.0, 0.0]);
        assert_eq!(click(true, from, near, Held::Map, false), Click::GiveMap);
        assert_eq!(click(true, from, near, Held::Nothing, true), Click::TakeMap);
        for (sneaks, at, held, has_map) in [
            (false, near, Held::Map, false),
            (false, near, Held::Nothing, true),
            (true, far, Held::Map, false),
            (true, near, Held::Map, true),
            (true, near, Held::Nothing, false),
            (true, near, Held::Other, true),
            (true, near, Held::Other, false),
        ] {
            assert_eq!(click(sneaks, from, at, held, has_map), Click::Nothing);
        }
    }

    #[test]
    fn a_block_is_rounded_to_0() {
        assert_eq!(block([-0.5, 9.0, 17.9]), [0, 17]);
        assert_eq!(block([-16.5, 9.0, -1.2]), [-16, -1]);
    }
}
