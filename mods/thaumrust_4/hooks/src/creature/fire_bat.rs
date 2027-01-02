use mod_api::*;

const IGNITE_RANGE_SQR: f64 = 6.25;
const IGNITE_TICKS: i32 = 80;

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(mob) = host.mob(entity) else {
        return;
    };
    let Some(target) = mob.target(host).map(LivingRef::entity) else {
        return;
    };
    let Some(at) = target.position(host) else {
        return;
    };
    let close = entity
        .distance_to_sqr(host, at)
        .is_some_and(|d| d <= IGNITE_RANGE_SQR);
    if close && target.is_on_fire(host) == Some(false) {
        target.set_remaining_fire_ticks(host, IGNITE_TICKS);
    }
}
