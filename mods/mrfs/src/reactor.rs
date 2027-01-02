pub const MODE_OFF: i64 = 0;
pub const MODE_COOL: i64 = 1;
pub const MODE_HEAT: i64 = 2;
pub const MODE_BALANCE: i64 = 3;

pub const TARGET_STEP: i64 = 100;
pub const FIELD_WATER_COOL: i64 = 50;
pub const WATER_COOLANT: i64 = 50;
pub const ICE_COOLANT: i64 = 100;
pub const LAVA_HEAT: i64 = 100;
pub const COOLANT_TICKS: u64 = 20;
pub const CHANNELS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Hold,
    Cool,
    Heat,
}

pub fn clamp_target(target: i64, max_heat: i64) -> i64 {
    target.clamp(0, max_heat.max(0))
}

pub fn step_target(target: i64, up: bool, max_heat: i64) -> i64 {
    clamp_target(
        target + if up { TARGET_STEP } else { -TARGET_STEP },
        max_heat,
    )
}

pub fn want(mode: i64, heat: i64, target: i64) -> Want {
    let (cool, heat_band) = match mode {
        MODE_COOL => (Some(50), None),
        MODE_HEAT => (None, Some(50)),
        MODE_BALANCE => (Some(100), Some(100)),
        _ => return Want::Hold,
    };
    if cool.is_some_and(|band| heat > target + band) {
        Want::Cool
    } else if heat_band.is_some_and(|band| heat < target - band) {
        Want::Heat
    } else {
        Want::Hold
    }
}

pub fn channels(active: bool, heat: i64, thresholds: [i64; 5]) -> [bool; CHANNELS] {
    let mut out = [false; CHANNELS];
    out[0] = active;
    for (index, threshold) in thresholds.iter().enumerate() {
        out[index + 1] = heat > *threshold;
    }
    out
}

pub fn connector_flip(last: bool, now: bool) -> bool {
    last != now
}
