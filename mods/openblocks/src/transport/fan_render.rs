//! The fan's model (`ModelFan`) and how far each fan's blade has turned.

use std::collections::HashMap;
use std::f32::consts::TAU;

/// A box of the model, turned about `pivot`; pixels and radians, y down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub offset: [f32; 2],
    pub pivot: [f32; 3],
    /// Which axis it is turned about, and how far.
    pub axis: [f32; 3],
    pub turn: f32,
}

/// The size the parts' texture offsets are for; the picture itself is twice as fine.
pub const TEXTURE: [f32; 2] = [32.0, 32.0];

const X: [f32; 3] = [1.0, 0.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];

/// One of the eight pieces of the ring around the blade.
const fn ring(x: f32, y: f32, turn: f32) -> Part {
    Part {
        at: [-0.5, 0.0, -0.5],
        size: [1.0, 4.0, 2.0],
        offset: [0.0, 0.0],
        pivot: [x, y, 0.0],
        axis: Z,
        turn,
    }
}

/// All of the fan that stands still.
pub const FRAME: [Part; 10] = [
    ring(3.54, 8.54, -2.786_124),
    ring(-5.0, 5.0, -0.411_236_8),
    ring(0.0, 10.0, -2.009_917),
    ring(-3.54, 8.54, -1.187_443),
    ring(5.0, 5.0, 2.751_217),
    ring(0.0, 0.0, 1.172_262),
    ring(3.54, 1.46, 1.968_194),
    ring(-3.54, 1.46, 0.339_151_6),
    // The stand and its foot.
    Part {
        at: [-0.5, -10.0, -0.5],
        size: [1.0, 10.0, 1.0],
        offset: [0.0, 6.0],
        pivot: [0.0, 15.0, -2.0],
        axis: X,
        turn: -0.111_535_8,
    },
    Part {
        at: [-3.0, 0.0, -3.0],
        size: [6.0, 1.0, 6.0],
        offset: [6.0, 0.0],
        pivot: [0.0, 15.0, -2.0],
        axis: Z,
        turn: 0.0,
    },
];

/// The blade, turned by `turn`.
pub const fn blade(turn: f32) -> Part {
    Part {
        at: [-5.0, -5.0, 0.0],
        size: [10.0, 10.0, 1.0],
        offset: [4.0, 7.0],
        pivot: [0.0, 5.0, -0.4],
        axis: Z,
        turn,
    }
}

/// How far the blades have turned that a client sees, by the fan's place. A blade that loses its
/// power stops where it is.
#[derive(Debug, Default)]
pub struct Blades(HashMap<[i32; 3], Blade>);

#[derive(Debug, Clone, Copy)]
struct Blade {
    turn: f32,
    ticked: i64,
}

/// A fan that did not tick for so long is gone.
const FORGOTTEN: i64 = 200;

impl Blades {
    /// A tick, at the time `now`, of the fan at `pos` that turns by `speed`.
    pub fn tick(&mut self, pos: [i32; 3], speed: f32, now: i64) {
        if let Some(blade) = self.0.get_mut(&pos) {
            // Kept below a full turn: a large number would lose its small steps.
            blade.turn = (blade.turn + speed) % TAU;
            blade.ticked = now;
            return;
        }
        // The time can also go back, in another world.
        self.0
            .retain(|_, blade| (now - blade.ticked).unsigned_abs() < FORGOTTEN.unsigned_abs());
        let turn = speed;
        self.0.insert(pos, Blade { turn, ticked: now });
    }

    /// Where the blade is `partial` of a tick later.
    pub fn at(&self, pos: [i32; 3], speed: f32, partial: f32) -> f32 {
        self.0.get(&pos).map_or(0.0, |blade| blade.turn) + speed * partial
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blade_turns_by_its_speed_and_stops_where_it_is() {
        let mut blades = Blades::default();
        let pos = [1, 2, 3];
        assert_eq!(blades.at(pos, 0.0, 0.5), 0.0);
        blades.tick(pos, 0.2, 10);
        blades.tick(pos, 0.2, 11);
        assert_eq!(blades.at(pos, 0.2, 0.5), 0.5);
        blades.tick(pos, 0.0, 12);
        assert_eq!(blades.at(pos, 0.0, 0.5), 0.4);
        assert_eq!(blades.at([0; 3], 0.0, 0.5), 0.0);
    }

    #[test]
    fn a_blade_stays_below_a_full_turn() {
        let mut blades = Blades::default();
        for now in 0..100_000 {
            blades.tick([0; 3], 1.0, now);
        }
        assert!((0.0..TAU).contains(&blades.at([0; 3], 0.0, 0.0)));
    }

    #[test]
    fn fans_that_are_gone_are_forgotten() {
        let mut blades = Blades::default();
        blades.tick([0; 3], 1.0, 100);
        blades.tick([1; 3], 1.0, 250);
        blades.tick([2; 3], 1.0, 350);
        assert_eq!(blades.0.len(), 2);
        blades.tick([3; 3], 1.0, 5);
        assert_eq!(blades.0.len(), 1);
    }

    #[test]
    fn the_ring_is_around_the_blade() {
        let [hub_x, hub_y, _] = blade(0.0).pivot;
        for part in &FRAME[..8] {
            let [x, y, _] = part.pivot;
            let away = (x - hub_x).hypot(y - hub_y);
            assert!((away - 5.0).abs() < 0.01, "{part:?}");
        }
    }
}
