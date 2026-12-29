//! The gun's arithmetic: where a held thing hangs, how hard a launch pushes,
//! which blocks the lists allow and what a shot costs in fuel.
//!
//! Positions and velocities are `[x, y, z]` in blocks and blocks per tick;
//! angles are in degrees, as the game gives them.

/// How far from the eyes a held thing hangs, in blocks.
pub const HOLD_DISTANCE: f64 = 3.5;

/// Launch power of the plain gun.
pub const LAUNCH_POWER: f64 = 10.0;

/// Launch power of the supercharged gun.
pub const SUPERCHARGED_LAUNCH_POWER: f64 = 12.0;

/// A target closer than this is launched as if it were this far away.
pub const MIN_LAUNCH_DISTANCE: f64 = 3.0;

/// A launch costs this many times the fuel of a pick up.
pub const LAUNCH_FUEL_FACTOR: i32 = 3;

/// Glowstone dust used by a pick up when no custom fuel is set.
pub const DEFAULT_FUEL_AMOUNT: i32 = 1;

/// The settings that decide what a shot costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuelSettings {
    /// `graviGunFuel`: the guns need fuel at all.
    pub enabled: bool,
    /// `customFuel`: use `custom_amount` in place of one glowstone dust.
    pub custom: bool,
    /// `customFuelAmount`: items for one pick up with custom fuel.
    pub custom_amount: i32,
}

impl Default for FuelSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            custom: false,
            custom_amount: 1,
        }
    }
}

/// The point a held thing is pulled to: 3.5 blocks from the eyes along the look.
pub fn hold_point(eyes: [f64; 3], yaw: f64, pitch: f64) -> [f64; 3] {
    let (yaw_sin, yaw_cos) = yaw.to_radians().sin_cos();
    let (pitch_sin, pitch_cos) = pitch.to_radians().sin_cos();
    [
        eyes[0] - HOLD_DISTANCE * yaw_sin * pitch_cos,
        eyes[1] - HOLD_DISTANCE * pitch_sin,
        eyes[2] + HOLD_DISTANCE * yaw_cos * pitch_cos,
    ]
}

/// The velocity a launch adds to its target.
///
/// `holder` and `target` are the two positions (feet), `eyes` the holder's eyes
/// and `target_middle` the middle of the target's box. Only the sideways push
/// depends on the gun and the distance.
pub fn launch_velocity(
    holder: [f64; 3],
    eyes: [f64; 3],
    target: [f64; 3],
    target_middle: [f64; 3],
    supercharged: bool,
) -> [f64; 3] {
    let power = if supercharged {
        SUPERCHARGED_LAUNCH_POWER
    } else {
        LAUNCH_POWER
    };
    let [dx, dy, dz] = [0, 1, 2].map(|axis| target[axis] - holder[axis]);
    let distance = (dx * dx + dy * dy + dz * dz)
        .sqrt()
        .max(MIN_LAUNCH_DISTANCE);
    let sideways = 0.3 * power / distance;
    [
        dx * sideways,
        (target_middle[1] - eyes[1]) * 0.52,
        dz * sideways,
    ]
}

/// The acceleration a dropped or launched fireball gets from its velocity.
pub fn fireball_acceleration(velocity: [f64; 3]) -> [f64; 3] {
    [
        velocity[0] / 8.0,
        velocity[1] / 8.0 - 0.03,
        velocity[2] / 8.0,
    ]
}

/// Whether hardness and the lists let the gun take a block.
///
/// `listed` is whether `grabBlockListIDs` names it, `whitelist` is
/// `grabBlockWhitelist`, and `forbidden` is `#gravrust_gun:cannot_grab`, which
/// refuses a block whatever the list says.
pub fn block_allowed(hardness: f32, listed: bool, whitelist: bool, forbidden: bool) -> bool {
    hardness >= 0.0 && !forbidden && listed == whitelist
}

/// How many items to take from each slot to pay `amount`, first slots first.
///
/// `counts` holds the fuel items in each main inventory slot, 0 for a slot with
/// anything else. `None` when they do not add up to `amount`: nothing is taken.
/// An `amount` of 0 or less is always paid, with nothing.
pub fn fuel_plan(counts: &[i32], amount: i32) -> Option<Vec<i32>> {
    let mut missing = amount.max(0);
    let plan = counts
        .iter()
        .map(|&count| {
            let taken = count.max(0).min(missing);
            missing -= taken;
            taken
        })
        .collect();
    (missing == 0).then_some(plan)
}

/// The fuel a pick up or a launch costs; 0 when it is free.
///
/// Free with fuel off, for creative players and under `keepInventory`.
pub fn fuel_cost(
    settings: &FuelSettings,
    creative: bool,
    keep_inventory: bool,
    launch: bool,
) -> i32 {
    if !settings.enabled || creative || keep_inventory {
        return 0;
    }
    let amount = if settings.custom {
        settings.custom_amount.max(0)
    } else {
        DEFAULT_FUEL_AMOUNT
    };
    if launch {
        amount.saturating_mul(LAUNCH_FUEL_FACTOR)
    } else {
        amount
    }
}
