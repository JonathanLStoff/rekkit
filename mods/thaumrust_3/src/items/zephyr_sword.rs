//! The Sword of the Zephyr: whom a blow reaches besides its target, and the wind around one who holds it up
//! (`ItemElementalSword`).

pub const SWORD: &str = "thaumrust_3:sword_of_the_zephyr";

/// How long it can be held up, in ticks: an hour, as every sword of the original.
pub const HOLD_TICKS: i32 = 72_000;
/// Between two gusts, each with its sound and 1 wear.
const GUST_TICKS: i32 = 20;

/// How far around the target's box a blow sweeps.
pub const SWEEP_REACH: f64 = 1.1;
/// How far around the holder's box the wind pushes.
pub const WIND_REACH: f64 = 2.5;

pub const SWING: &str = "thaumrust_3:swing";
pub const SWING_VOLUME: f32 = 1.0;
pub const WIND: &str = "thaumrust_3:wind";
pub const WIND_VOLUME: f32 = 0.5;

/// The radius of the smoke around the holder.
pub const SMOKE_RADIUS: f32 = 1.5;

/// What the speed and the distance of a fall are divided by each tick.
const SLOWING: f64 = 1.2;

/// Of either sound; `roll` is in 0..1.
pub fn pitch(roll: f32) -> f32 {
    0.9 + roll * 0.2
}

/// Whether the wind blows up anew with `remaining` ticks left to hold: at once, then every second.
pub fn gusts(remaining: i32) -> bool {
    (HOLD_TICKS - remaining) % GUST_TICKS == 0
}

/// A box, as its lowest and highest corner, with `reach` more on every side.
pub fn grown([low, high]: [[f64; 3]; 2], reach: f64) -> [[f64; 3]; 2] {
    [low.map(|c| c - reach), high.map(|c| c + reach)]
}

/// The speed the wind adds in a tick to what stands at `at`, away from the `holder`.
pub fn push(holder: [f64; 3], at: [f64; 3]) -> [f64; 3] {
    let way: [f64; 3] = std::array::from_fn(|i| at[i] - holder[i]);
    let distance = way.iter().map(|c| c * c).sum::<f64>().sqrt() + 0.1;
    way.map(|c| c / 2.5 / distance)
}

/// The next vertical speed of a holder who moves by `up`: only a fall is slowed.
pub fn slowed(up: f64) -> f64 {
    if up < 0.0 { up / SLOWING } else { up }
}

/// How far a holder counts as fallen after another tick of it.
pub fn fallen(distance: f64) -> f64 {
    distance / SLOWING
}

/// The height the smoke does not sink below, for a holder with the feet at `feet`.
pub fn smoke_floor(feet: f64, on_ground: bool) -> i32 {
    if on_ground {
        feet.floor() as i32
    } else {
        (feet - 2.0) as i32
    }
}

/// The speed of the puff along the ground; `roll` is in 0..1.
pub fn ground_smoke(roll: f32) -> [f64; 3] {
    let (sin, cos) = (f64::from(roll) * std::f64::consts::TAU).sin_cos();
    [-sin / 5.0, 0.0, cos / 5.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_wears_at_the_start_and_every_second() {
        let worn = (0..=60).filter(|tick| gusts(HOLD_TICKS - tick));
        assert_eq!(worn.collect::<Vec<i32>>(), [0, 20, 40, 60]);
    }

    #[test]
    fn a_long_fall_never_counts_for_three_blocks() {
        let (mut speed, mut distance) = (0.0_f64, 0.0_f64);
        for _ in 0..200 {
            speed = slowed(speed);
            distance = fallen(distance) - speed;
            speed = (speed - 0.08) * 0.98;
            assert!(distance < 3.0);
        }
        assert!(-slowed(speed) < 0.4);
    }

    #[test]
    fn only_a_fall_is_slowed() {
        assert_eq!(slowed(0.42), 0.42);
        assert!((slowed(-1.2) + 1.0).abs() < 1e-9);
    }

    #[test]
    fn the_wind_blows_straight_away_from_the_holder() {
        let near = push([0.0; 3], [1.0, 0.0, 0.0]);
        assert!((near[0] - 1.0 / 2.5 / 1.1).abs() < 1e-9);
        assert_eq!(near[1..], [0.0, 0.0]);
        let far = push([0.0; 3], [0.0, 0.0, -2.0]);
        assert!((far[2] + 2.0 / 2.5 / 2.1).abs() < 1e-9);
        assert_eq!(push([4.0; 3], [4.0; 3]), [0.0; 3]);
    }

    #[test]
    fn it_reaches_past_the_box_on_every_side() {
        let sides = grown([[0.0; 3], [1.0, 2.0, 1.0]], 2.5);
        assert_eq!(sides, [[-2.5; 3], [3.5, 4.5, 3.5]]);
    }

    #[test]
    fn the_smoke_sinks_two_blocks_under_one_in_the_air() {
        assert_eq!(smoke_floor(64.5, true), 64);
        assert_eq!(smoke_floor(64.5, false), 62);
        assert_eq!(smoke_floor(-3.5, true), -4);
    }

    #[test]
    fn the_puff_runs_along_the_ground() {
        for roll in [0.0, 0.3, 0.9] {
            let [x, y, z] = ground_smoke(roll);
            assert_eq!(y, 0.0);
            assert!((x.hypot(z) - 0.2).abs() < 1e-9);
        }
    }

    #[test]
    fn both_sounds_vary_by_a_tenth() {
        assert_eq!(pitch(0.0), 0.9);
        assert!((pitch(1.0) - 1.1).abs() < 1e-6);
    }
}
