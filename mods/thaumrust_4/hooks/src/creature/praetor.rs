use super::boss::{self, Boss};
use super::guardian;
use mod_api::*;

const MAX_HEALTH: f32 = 125.0;
const ATTACK_BASE: f64 = 5.0;
const ORB_SPEED: f64 = 0.66;
const TITLES: usize = 15;

pub(super) fn joined(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let boss: Boss = boss::set_title(host, id, TITLES);
    let health = host
        .living(entity)
        .and_then(|living| living.health(&*host))
        .unwrap_or(MAX_HEALTH);
    boss::store(host, id, boss, health);
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let mut boss = boss::load(host, id);
    let Some(health) = boss::common(host, id, &mut boss, ATTACK_BASE) else {
        return;
    };
    if let Some(at) = guardian::aim(host, id) {
        let _ = guardian::shoot(host, id, at, ORB_SPEED);
    }
    boss::store(host, id, boss, health);
}
