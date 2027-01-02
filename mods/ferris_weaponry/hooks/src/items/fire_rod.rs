use super::allowed;
use super::melee::player_struck;
use crate::entities::cannon::rng;
use crate::entities::projectile::{Puff, puff};
use ferris_weaponry::weapons::{
    FIRE_ROD_TIP_ANGLE, FIRE_ROD_TIP_ONE_IN, ahead, fire_rod_burn_ticks,
};
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

const FIRE_ROD: &str = "ferris_weaponry:fire_rod";
const MOST_STRUCK: usize = 256;

static ROD: Mutex<Option<ItemKey>> = Mutex::new(None);
static STRUCK: Mutex<Vec<EntityRef>> = Mutex::new(Vec::new());

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn set_alight(host: &mut dyn ServerHost, victim: EntityRef) -> Option<()> {
    let level = victim.level(host)?;
    let ticks = fire_rod_burn_ticks(&mut rng(host, level)) as i32;
    if victim.fire_ticks(host).is_none_or(|left| left < ticks) {
        victim.set_remaining_fire_ticks(host, ticks);
    }
    Some(())
}

fn glow(host: &mut dyn ServerHost) -> Option<()> {
    let entity = host.acting_player()?.entity();
    if entity.is_under_water(host) != Some(false) {
        return None;
    }
    let level = entity.level(host)?;
    let eye = entity.eye_position(host)?;
    let [yaw, pitch] = entity.rotation(host)?.map(f64::from);
    let tip = ahead(eye, (yaw, pitch), FIRE_ROD_TIP_ANGLE);
    let mut rng = rng(host, level);
    for particle in [Puff::Flame, Puff::Smoke] {
        if rng
            .next_u64()
            .is_multiple_of(u64::from(FIRE_ROD_TIP_ONE_IN))
        {
            puff(host, level, particle, tip, [0.0; 3]);
        }
    }
    Some(())
}

struct Rod;

#[mod_api::horizon_part]
impl ItemPart for Rod {
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        if allowed(FIRE_ROD)
            && let Some(victim) = host.entity(event.entity)
        {
            set_alight(host, victim);
        }
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if event.selected && allowed(FIRE_ROD) {
            glow(host);
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(FIRE_ROD);
    r.item_part(item, Rod);
    *lock(&ROD) = Some(item);
}

pub fn living_damage_post(level: &dyn LevelRandomHost, event: &LivingDamagePostEvent<'_>) {
    let Some((victim, attacker)) = player_struck(level, event) else {
        return;
    };
    let rod = *lock(&ROD);
    let with_rod = attacker.with_hand_item(Hand::Main, |stack| {
        stack.is_some_and(|stack| Some(stack.item()) == rod)
    });
    if with_rod && allowed(FIRE_ROD) {
        let mut struck = lock(&STRUCK);
        if struck.len() < MOST_STRUCK {
            struck.push(victim.entity());
        }
    }
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let struck = std::mem::take(&mut *lock(&STRUCK));
    for victim in struck {
        set_alight(host, victim);
    }
}

pub fn server_stopped() {
    lock(&STRUCK).clear();
}
