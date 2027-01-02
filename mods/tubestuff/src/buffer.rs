pub const SLOTS: usize = 18;
pub const OUT_OF_RANGE: &str = "Slot number out of range";
pub const NOT_OVERRIDE: &str = "Not in override mode";
pub const BUSY: &str = "busy";
pub const SAME: &str = "Source and destination are the same";
pub const INSUFFICIENT: &str = "Insufficient items in source slot";
pub const DIFFERENT: &str = "Cannot stack different items";
pub const OVERFLOW: &str = "Would exceed maximum stack size";

pub fn delay(non_empty: usize) -> i32 {
    100 - 5 * non_empty as i32
}

pub fn slot_index(n: f64) -> Option<usize> {
    (n.fract() == 0.0 && n >= 0.0 && n < SLOTS as f64).then_some(n as usize)
}

pub fn output_source(slots: &[(u32, u32)]) -> Option<usize> {
    let filled = || slots.iter().enumerate().filter(|(_, slot)| slot.0 > 0);
    let (largest, &(count, max)) = filled().max_by_key(|(_, slot)| slot.0)?;
    if count * 2 >= max {
        return Some(largest);
    }
    filled().min_by_key(|(_, slot)| slot.0).map(|(at, _)| at)
}

pub fn to_front(source: usize) -> Option<(usize, usize)> {
    (source != 0).then_some((0, source))
}

pub fn emit_check(override_on: bool, slot: f64, pending: bool) -> Result<usize, &'static str> {
    if !override_on {
        return Err(NOT_OVERRIDE);
    }
    let at = slot_index(slot).ok_or(OUT_OF_RANGE)?;
    if pending {
        return Err(BUSY);
    }
    Ok(at)
}

pub fn move_check(
    from: usize,
    to: usize,
    count: u32,
    from_count: u32,
    to_count: u32,
    to_clash: bool,
    max: u32,
) -> Result<(), &'static str> {
    if from == to {
        return Err(SAME);
    }
    if from_count < count {
        return Err(INSUFFICIENT);
    }
    if to_clash {
        return Err(DIFFERENT);
    }
    if to_count + count > max {
        return Err(OVERFLOW);
    }
    Ok(())
}
