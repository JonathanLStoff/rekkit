//! `TileEntityElectricMachine#setOverclockRates`: the upgrade counts give the machine's rates.

use super::Kind;

/// Upgrade counts: the stack sizes summed per kind over the four upgrade slots.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub overclockers: u32,
    pub transformers: u32,
    pub storage: u32,
}

/// The rates `setOverclockRates` derives. None of them is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rates {
    /// `energyConsume`: EU per tick.
    pub eu_per_tick: i32,
    /// `operationLength`: ticks per operation.
    pub length: i32,
    /// `maxInput`: the largest safe packet.
    pub max_in: i32,
    /// `maxEnergy`: the buffer size.
    pub capacity: i32,
    /// `tier`: `transformers + 1`.
    pub tier: i32,
}

/// `overclockerCount` is clamped to this.
pub const MAX_OVERCLOCKERS: u32 = 32;
/// `transformerCount` is clamped to this.
pub const MAX_TRANSFORMERS: u32 = 10;
/// EU of buffer per storage upgrade.
const STORAGE_STEP: i64 = 10_000;

/// `setOverclockRates`: the rates for `kind` with these upgrade counts.
pub fn rates(kind: Kind, counts: Counts) -> Rates {
    let overclockers = counts.overclockers.min(MAX_OVERCLOCKERS);
    let transformers = counts.transformers.min(MAX_TRANSFORMERS);
    let oc = overclockers as i32;

    let eu_per_tick = (f64::from(kind.eu_per_tick()) * 1.6_f64.powi(oc)) as i32;
    let length = ((f64::from(kind.length()) * 0.7_f64.powi(oc) + 0.5).floor() as i32).max(1);
    let max_in = kind.max_in() << (2 * transformers);

    let default_storage = i64::from(kind.eu_per_tick()) * i64::from(kind.length());
    let capacity =
        default_storage + i64::from(counts.storage) * STORAGE_STEP + i64::from(max_in) - 1;

    Rates {
        eu_per_tick,
        length,
        max_in,
        capacity: capacity.min(i64::from(i32::MAX)) as i32,
        tier: transformers as i32 + 1,
    }
}

/// `progress = round(previousProgress * operationLength)`: keeps the fraction done when the
/// length changes. `old_length` 0 means nothing was running.
pub fn rescale_progress(progress: i32, old_length: i32, new_length: i32) -> i32 {
    if old_length <= 0 {
        return 0;
    }
    let fraction = f64::from(progress) / f64::from(old_length);
    (fraction * f64::from(new_length) + 0.5).floor() as i32
}
