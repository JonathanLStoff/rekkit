use super::boss::{self, Boss};
use super::{guardian, saved};
use mod_api::*;

const MAX_HEALTH: f32 = 250.0;
const REBOOT_TICKS: u32 = 100;
const REBOOT_HEAL: f32 = 2.0;
const CHARGE_MAX: u32 = 150;
const SHOT_MIN: u32 = 15;
const SHOT_SPREAD: u32 = 5;
const ORB_SPEED: f64 = 0.66;
const ATTACK_BASE: f64 = 10.0;
const HEAD_HEIGHT: f64 = 3.0;
const BLAST_POWER: f32 = 2.0;
const ARC_MIN: u32 = 2;
const ARC_SPREAD: u32 = 3;
const ARC_STEPS: u32 = 8;
const ARC_COLOUR: [f32; 3] = [0.6, 0.9, 1.0];

pub(super) fn joined(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let mut boss = saved::read(host, id).boss;
    boss.timer = REBOOT_TICKS;
    let health = host
        .living(entity)
        .and_then(|living| living.health(&*host))
        .unwrap_or(MAX_HEALTH);
    boss::store(host, id, boss, health);
}

pub fn tick(host: &mut dyn ServerHost, id: u32) {
    let mut boss = boss::load(host, id);
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(health) = boss::common(host, id, &mut boss, ATTACK_BASE) else {
        return;
    };
    if boss.breaking {
        boss.breaking = false;
        boss.headless = true;
        boss.timer = REBOOT_TICKS;
        boss.charge = 0;
        boss.charging = false;
        blast(host, entity);
    }
    if boss.timer > 0 {
        boss.timer -= 1;
        if let Some(living) = host.living(entity) {
            living.heal(host, REBOOT_HEAL);
        }
    } else if boss.headless {
        beam(host, id, entity, &mut boss);
    }
    boss::store(host, id, boss, health);
}

fn blast(host: &mut dyn ServerHost, entity: EntityRef) {
    let Some(level) = entity.level(host) else {
        return;
    };
    let Some(at) = entity.position(host) else {
        return;
    };
    let centre = [at[0], at[1] + HEAD_HEIGHT, at[2]];
    let _ = level.explode(
        host,
        None,
        centre,
        BLAST_POWER,
        false,
        ExplosionInteraction::None,
        ExplosionSettings::default(),
    );
}

fn arc(host: &mut dyn ServerHost, id: u32, entity: EntityRef) {
    let Some(at) = entity.position(host) else {
        return;
    };
    let from = [at[0], at[1] + HEAD_HEIGHT, at[2]];
    let reach = f64::from(ARC_MIN + saved::roll(host, id, ARC_SPREAD).unwrap_or(0));
    let spin = f64::from(saved::roll(host, id, 360).unwrap_or(0)).to_radians();
    let to = [
        from[0] + reach * spin.cos(),
        at[1],
        from[2] + reach * spin.sin(),
    ];
    for step in 0..=ARC_STEPS {
        let t = f64::from(step) / f64::from(ARC_STEPS);
        let point = [
            from[0] + (to[0] - from[0]) * t,
            from[1] + (to[1] - from[1]) * t,
            from[2] + (to[2] - from[2]) * t,
        ];
        boss::dust(host, entity, point, ARC_COLOUR);
    }
}

fn beam(host: &mut dyn ServerHost, id: u32, entity: EntityRef, boss: &mut Boss) {
    if boss.charging {
        arc(host, id, entity);
        boss.charge += 1;
        if boss.charge >= CHARGE_MAX {
            boss.charging = false;
        }
        return;
    }
    if boss.charge == 0 {
        boss.charging = true;
        return;
    }
    let Some(at) = guardian::aim(host, id) else {
        return;
    };
    let cost = SHOT_MIN + saved::roll(host, id, SHOT_SPREAD).unwrap_or(0);
    if guardian::shoot(host, id, at, ORB_SPEED).is_some() {
        boss.charge = boss.charge.saturating_sub(cost);
    }
}
