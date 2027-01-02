use super::bites::due;
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;

const RANGE_MIN_SQR: f64 = 9.0;
const RANGE_MAX_SQR: f64 = 36.0;
pub(super) const LOOK_COS: f64 = 0.5;
const RING: f64 = 5.0;
const RING_TURN: f64 = std::f64::consts::FRAC_PI_4;
const SHY_SPEED: f64 = 0.3;
const SHY_PERIOD: u32 = 4;
const RECOVER_TICKS: u32 = 100;
const ARRIVED_SQR: f64 = 0.25;

static HURT: Mutex<Option<HashMap<u32, u32>>> = Mutex::new(None);

pub(super) fn clear() {
    if let Ok(mut m) = HURT.lock() {
        *m = None;
    }
}

pub(super) fn struck(id: u32) {
    if let Ok(mut hurt) = HURT.lock() {
        hurt.get_or_insert_with(HashMap::new)
            .insert(id, RECOVER_TICKS);
    }
}

pub(super) fn cool(id: u32) {
    let Ok(mut hurt) = HURT.lock() else {
        return;
    };
    let map = hurt.get_or_insert_with(HashMap::new);
    let Some(left) = map.get_mut(&id) else {
        return;
    };
    *left -= 1;
    if *left == 0 {
        map.remove(&id);
    }
}

fn recently_hurt(id: u32) -> bool {
    HURT.lock()
        .ok()
        .and_then(|mut hurt| hurt.get_or_insert_with(HashMap::new).get(&id).copied())
        .is_some()
}

fn side(id: u32) -> bool {
    id.wrapping_mul(2_654_435_761) >> 31 == 1
}

pub(super) fn gazes(
    host: &mut dyn ServerHost,
    target: EntityRef,
    offset: [f64; 3],
    dist_sqr: f64,
) -> bool {
    let Some([yaw, pitch]) = target.rotation(host) else {
        return false;
    };
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    let look = [
        -pitch.cos() * yaw.sin(),
        -pitch.sin(),
        pitch.cos() * yaw.cos(),
    ];
    let length = dist_sqr.sqrt();
    let facing: f64 = look
        .iter()
        .zip(offset.iter())
        .map(|(l, o)| l * o / length)
        .sum();
    facing >= LOOK_COS
}

pub(super) fn tick(host: &mut dyn ServerHost, id: u32) -> bool {
    if recently_hurt(id) || !due(id, SHY_PERIOD) {
        return false;
    }
    let Some(entity) = host.entity(id) else {
        return false;
    };
    let Some(mob) = host.mob(entity) else {
        return false;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return false;
    };
    let (Some(me), Some(them)) = (entity.position(host), target.position(host)) else {
        return false;
    };
    let offset = [me[0] - them[0], me[1] - them[1], me[2] - them[2]];
    let dist_sqr: f64 = offset.iter().map(|v| v * v).sum();
    if !(RANGE_MIN_SQR..=RANGE_MAX_SQR).contains(&dist_sqr)
        || !gazes(host, target, offset, dist_sqr)
    {
        return false;
    }
    let turn = if side(id) { RING_TURN } else { -RING_TURN };
    let bearing = offset[2].atan2(offset[0]) + turn;
    let step = [
        them[0] + RING * bearing.cos() - me[0],
        0.0,
        them[2] + RING * bearing.sin() - me[2],
    ];
    let step_sqr = step[0] * step[0] + step[2] * step[2];
    if step_sqr < ARRIVED_SQR {
        return true;
    }
    let length = step_sqr.sqrt();
    entity.set_velocity(
        host,
        [
            step[0] / length * SHY_SPEED,
            0.0,
            step[2] / length * SHY_SPEED,
        ],
    );
    true
}
