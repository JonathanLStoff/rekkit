use super::{leash_home, nbt_int, open_bar, stored_home, sync_bar, sync_viewers};
use mod_api::*;
use rekkit_hooks::Game;

const NAME: &str = "Minoshroom";
const MAX_HEALTH: f32 = 120.0;
const LEASH: [f64; 3] = [24.0, 12.0, 24.0];
const AXE: &str = "twilight_forust:minotaur_axe";
const AXE_GIVEN: &str = "AxeGiven";

pub(super) fn tick(host: &mut dyn ServerHost, id: u32) {
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(here) = entity.position(host) else {
        return;
    };
    let home = stored_home(host, entity, here);
    arm(host, entity);
    open_bar(host, id, NAME, MAX_HEALTH);
    let health = host
        .living(entity)
        .and_then(|living| living.health(host))
        .unwrap_or(MAX_HEALTH);
    sync_bar(host, id, health);
    if let Some(level) = entity.level(host) {
        sync_viewers(host, id, level, here);
    }
    if !leash_home(host, entity, home, here, LEASH) {
        crate::creature::minotaur::charge_tick(host, id);
    }
}

fn arm(host: &mut dyn ServerHost, entity: EntityRef) -> Option<()> {
    let nbt = entity.nbt(host)?;
    if nbt_int(&nbt, AXE_GIVEN) == Some(1) {
        return Some(());
    }
    let key = Game::new(host)?.key(AXE)?;
    let stack = ItemStack::new(key, 1)?;
    host.living(entity)?
        .set_hand_item(host, Hand::Main, Some(stack))
        .ok()?;
    let mut add = Compound::default();
    add.insert(AXE_GIVEN.into(), Tag::Int(1));
    entity.merge_nbt(host, add);
    Some(())
}

pub(super) fn drop_chance(kind: &str, chance: &mut f32) {
    if kind == "twilight_forust:minoshroom" {
        *chance = 1.0;
    }
}
