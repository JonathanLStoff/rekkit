//! A mob a player kills now and then leaves its trophy.

use mod_api::*;
use ox::base::config::settings;
use ox::decor::trophy_drop::{DELAY, left};

use super::trophy::{TROPHY, stack_of};

const LOOTING: &str = "minecraft:looting";

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn living_drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Option<()> {
    let settings = settings();
    if !settings.switches.has(TROPHY) {
        return None;
    }
    let mobs_drop = host.game_rule("minecraft:mob_drops");
    if matches!(mobs_drop, Ok(GameRuleValue::Bool(false))) {
        return None;
    }
    let level = host.level(host.dimension())?;
    let looting = u32::try_from(event.source.causing)
        .ok()
        .and_then(|killer| host.living(host.entity(killer)?))
        .filter(|killer| killer.player(&*host).is_some())
        .and_then(|killer| killer.enchantment_level(&*host, EquipmentSlot::MainHand, LOOTING))
        .unwrap_or(0);
    let looting = i32::try_from(looting).unwrap_or(0);
    let chance = settings.trophy.trophy_drop_chance;
    let kind = left(event.kind, event.recently_hit, looting, chance, || {
        let rolls = level.with_random(host, |random| [random.next_double(), random.next_double()]);
        // Without a random number none is left.
        rolls.unwrap_or([0.0, 1.0])
    })?;
    let entity = host.entity(event.entity)?;
    let at = entity.position(&*host)?;
    let stack = stack_of(&*host, kind, None)?;
    // As an item entity is made: up, and a little to any side.
    let sideways = level.with_random(host, |random| {
        [(); 2].map(|()| random.next_double() * 0.2 - 0.1)
    });
    let [x, z] = sideways.unwrap_or_default();
    let drop = ItemDrop::new(stack, at, [x, 0.2, z], DELAY);
    event.drops.push(drop);
    None
}
