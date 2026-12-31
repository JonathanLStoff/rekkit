use super::boss::{self, Boss};
use super::{CULTIST_CLERIC, CULTIST_KNIGHT, PRAETOR, saved};
use mod_api::*;

const MAX_HEALTH: f32 = 500.0;
const FIRST_WAIT: u32 = 200;
const IDLE_WAIT: u32 = 30;
const IDLE_SPREAD: u32 = 30;
const GATE_RANGE: f64 = 48.0;
const TOUCH_RANGE: f64 = 3.0;
const TOUCH_DAMAGE: f32 = 8.0;
const CULTIST_RANGE: f64 = 32.0;
const CULTIST_TIME: u32 = 20;
const MINION_WAIT: u32 = 15;
const MINION_SPREAD: u32 = 10;
const MINION_LATE_WAIT: u32 = 5;
const BOSS_WAIT: u32 = 50;
const BOSS_SPREAD: u32 = 50;
const LAST_MINION_STAGE: u32 = 12;
const KNIGHT_ONE_IN: u32 = 3;
const SELF_DAMAGE: u32 = 5;
const LIFT: f64 = 1.0;
const MAGIC: &str = "minecraft:magic";
const GENERIC: &str = "minecraft:generic";

pub(super) fn joined(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let mut boss = saved::read(host, id).boss;
    boss.timer = FIRST_WAIT;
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
    let Some(health) = boss::common(host, id, &mut boss, 0.0) else {
        return;
    };
    entity.set_velocity(host, [0.0; 3]);
    if let (true, Some(living)) = (boss.stage < LAST_MINION_STAGE, host.living(entity)) {
        living.heal(host, 1.0);
    }
    let centre = entity.position(host).unwrap_or([0.0; 3]);
    if boss::players_within(host, entity, centre, GATE_RANGE).is_empty() {
        boss.timer = IDLE_WAIT + saved::roll(host, id, IDLE_SPREAD).unwrap_or(0);
    } else {
        act(host, id, &mut boss, entity, centre);
    }
    boss::store(host, id, boss, health);
}

fn act(host: &mut dyn ServerHost, id: u32, boss: &mut Boss, entity: EntityRef, centre: [f64; 3]) {
    for player in boss::players_within(host, entity, centre, TOUCH_RANGE) {
        let _ = player.hurt(host, MAGIC, TOUCH_DAMAGE, None, None);
    }
    let cultists =
        boss::near_kind(host, entity, centre, CULTIST_RANGE, &boss::cultist_ids()).len() as u32;
    let timing = cultists * CULTIST_TIME;
    if boss.timer > 0 {
        boss.timer -= 1;
    } else if boss.stage < LAST_MINION_STAGE {
        minion(host, id, boss, centre, timing);
    } else if boss.stage == LAST_MINION_STAGE {
        boss.stage += 1;
        boss.timer = BOSS_WAIT + timing * 2 + saved::roll(host, id, BOSS_SPREAD).unwrap_or(0);
        boss::spawn(host, PRAETOR, [centre[0], centre[1] + LIFT, centre[2]]);
    } else {
        let damage = SELF_DAMAGE + saved::roll(host, id, SELF_DAMAGE).unwrap_or(0);
        let _ = entity.hurt(host, GENERIC, damage as f32, None, None);
    }
}

fn minion(host: &mut dyn ServerHost, id: u32, boss: &mut Boss, centre: [f64; 3], timing: u32) {
    let kind = if saved::roll(host, id, KNIGHT_ONE_IN) == Some(0) {
        CULTIST_CLERIC
    } else {
        CULTIST_KNIGHT
    };
    boss::spawn(host, kind, [centre[0], centre[1] + 0.25, centre[2]]);
    let stage = boss.stage;
    boss.stage += 1;
    boss.timer = if stage < 5 {
        (MINION_WAIT + saved::roll(host, id, MINION_SPREAD - stage).unwrap_or(0))
            .saturating_sub(stage)
    } else {
        timing + saved::roll(host, id, MINION_LATE_WAIT + timing / 3).unwrap_or(0)
    };
}
