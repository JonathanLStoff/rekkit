//! The gun's arithmetic against numbers worked out by hand from the spec.

use gravrust_gun::rules::{
    block_allowed, fireball_acceleration, fuel_cost, fuel_plan, hold_point, launch_velocity,
    FuelSettings,
};

const HOLDER: [f64; 3] = [10.0, 64.0, -5.0];
const EYES: [f64; 3] = [10.0, 65.62, -5.0];

#[track_caller]
fn assert_close(actual: [f64; 3], expected: [f64; 3]) {
    for axis in 0..3 {
        assert!(
            (actual[axis] - expected[axis]).abs() < 1e-9,
            "{actual:?} is not {expected:?}"
        );
    }
}

#[test]
fn hold_point_is_three_and_a_half_blocks_along_the_look() {
    // Yaw 0 looks to +z, 90 to -x; pitch 90 is straight down.
    assert_close(hold_point(EYES, 0.0, 0.0), [10.0, 65.62, -1.5]);
    assert_close(hold_point(EYES, 90.0, 0.0), [6.5, 65.62, -5.0]);
    assert_close(hold_point(EYES, 0.0, 90.0), [10.0, 62.12, -5.0]);
    // Pitch -30: up 1.75, and 3.5 * cos 30 = 3.031088913 to -z.
    assert_close(
        hold_point(EYES, 180.0, -30.0),
        [10.0, 67.37, -8.031_088_913_245_535],
    );
}

#[test]
fn launch_at_distance_one_counts_as_three() {
    let target = [11.0, 64.0, -5.0];
    let middle = [11.0, 64.9, -5.0];
    // x: 1 * 0.3 * 10 / 3; y: (64.9 - 65.62) * 0.52.
    assert_close(
        launch_velocity(HOLDER, EYES, target, middle, false),
        [1.0, -0.3744, 0.0],
    );
    assert_close(
        launch_velocity(HOLDER, EYES, target, middle, true),
        [1.2, -0.3744, 0.0],
    );
}

#[test]
fn launch_at_distance_three_and_beyond() {
    let target = [10.0, 64.0, -8.0];
    let middle = [10.0, 66.62, -8.0];
    assert_close(
        launch_velocity(HOLDER, EYES, target, middle, false),
        [0.0, 0.52, -3.0],
    );
    assert_close(
        launch_velocity(HOLDER, EYES, target, middle, true),
        [0.0, 0.52, -3.6],
    );
    // 3 across and 4 up is 5 away: 3 * 0.3 * 10 / 5. Height counts in the distance.
    let above = [13.0, 68.0, -5.0];
    let above_middle = [13.0, 68.62, -5.0];
    assert_close(
        launch_velocity(HOLDER, EYES, above, above_middle, false),
        [1.8, 1.56, 0.0],
    );
}

#[test]
fn fireball_keeps_an_eighth_and_sinks() {
    assert_close(fireball_acceleration([0.8, 1.6, -2.4]), [0.1, 0.17, -0.3]);
    assert_close(fireball_acceleration([0.0; 3]), [0.0, -0.03, 0.0]);
}

#[test]
fn blacklist_refuses_listed_blocks() {
    assert!(block_allowed(1.5, false, false, false));
    assert!(!block_allowed(1.5, true, false, false));
    assert!(!block_allowed(1.5, false, false, true));
}

#[test]
fn whitelist_takes_only_listed_blocks_and_never_forbidden_ones() {
    assert!(block_allowed(1.5, true, true, false));
    assert!(!block_allowed(1.5, false, true, false));
    assert!(!block_allowed(1.5, true, true, true));
}

#[test]
fn unbreakable_blocks_stay_even_when_whitelisted() {
    assert!(block_allowed(0.0, false, false, false));
    assert!(!block_allowed(-1.0, false, false, false));
    assert!(!block_allowed(-1.0, true, true, false));
}

#[test]
fn fuel_comes_from_the_first_slots_on() {
    // Split over two stacks, past a slot with something else in it.
    assert_eq!(fuel_plan(&[0, 2, 0, 5], 3), Some(vec![0, 2, 0, 1]));
    assert_eq!(fuel_plan(&[64, 64], 3), Some(vec![3, 0]));
    assert_eq!(fuel_plan(&[1, 2], 3), Some(vec![1, 2]));
}

#[test]
fn fuel_one_short_takes_nothing() {
    assert_eq!(fuel_plan(&[1, 0, 1], 3), None);
    assert_eq!(fuel_plan(&[], 1), None);
}

#[test]
fn no_fuel_asked_always_succeeds() {
    assert_eq!(fuel_plan(&[0, 4], 0), Some(vec![0, 0]));
    assert_eq!(fuel_plan(&[4], -2), Some(vec![0]));
    assert_eq!(fuel_plan(&[], 0), Some(vec![]));
}

#[test]
fn fuel_cost_by_settings() {
    let off = FuelSettings::default();
    assert_eq!(fuel_cost(&off, false, false, true), 0);

    let glowstone = FuelSettings {
        enabled: true,
        custom: false,
        custom_amount: 7,
    };
    assert_eq!(fuel_cost(&glowstone, false, false, false), 1);
    assert_eq!(fuel_cost(&glowstone, false, false, true), 3);

    let custom = FuelSettings {
        custom: true,
        ..glowstone
    };
    assert_eq!(fuel_cost(&custom, false, false, false), 7);
    assert_eq!(fuel_cost(&custom, false, false, true), 21);

    // Creative players and keepInventory are free, for a launch too.
    assert_eq!(fuel_cost(&custom, true, false, true), 0);
    assert_eq!(fuel_cost(&custom, false, true, true), 0);

    let nothing = FuelSettings {
        custom_amount: -2,
        ..custom
    };
    assert_eq!(fuel_cost(&nothing, false, false, true), 0);
}
