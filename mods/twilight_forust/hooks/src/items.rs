mod armour;
mod blank_map;
mod charms;
mod crumble;
pub(crate) mod magnet;
mod map_fill;
mod map_view;
mod moonworm;
mod ore_meter;
mod peacock;
mod powder;
mod scepter_life;
mod tools;
mod twilight_bolt;
mod zombie_scepter;

pub(crate) fn clear() {
    ore_meter::clear();
    armour::clear();
    tools::clear();
}

use mod_api::*;

pub const ID: &str = "twilight_forust";

const FAN: &str = "twilight_forust:peacock_feather_fan";

fn hold(host: HostSide, event: &UseItemEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    if event.hand != Hand::Main {
        return None;
    }
    let living = LivingRef::new(host.player(event.player)?.entity());
    living.start_using_item(host, Hand::Main);
    Some(InteractionResult::Success)
}

pub fn item_durability_cancel(event: &mut ItemDurabilityCancelEvent<'_>) {
    tools::item_durability_cancel(event);
}

pub fn break_speed(host: HostSide, event: &mut PlayerBreakSpeedEvent) {
    tools::break_speed(host, event);
}

pub fn attack(host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) {
    tools::attack(host, event);
}

pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> bool {
    tools::break_block(host, event)
}

pub fn block_drops(event: &mut BlockDropsEvent<'_>) {
    tools::block_drops(event);
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(twilight_forust::items::POWDER);
    r.item_part(item, powder::Powder);
    let fan = r.item_key(FAN);
    r.item_part(fan, peacock::Fan);
    let ore_magnet = r.item_key(magnet::MAGNET);
    r.item_part(ore_magnet, magnet::Magnet);
    let life_drain = r.item_key(scepter_life::ITEM);
    r.item_part(life_drain, scepter_life::LifeDrain);
    let horn = r.item_key(crumble::HORN);
    r.item_part(horn, crumble::Horn);
    let zombie = r.item_key(zombie_scepter::WAND);
    r.item_part(zombie, zombie_scepter::ZombieWand);
    let meter = r.item_key(ore_meter::ITEM);
    r.item_part(meter, ore_meter::Meter);
    let queen = r.item_key(moonworm::QUEEN);
    r.item_part(queen, moonworm::Queen);
    let wand = r.item_key(twilight_bolt::WAND);
    r.item_part(wand, twilight_bolt::Scepter);
    for (i, id) in blank_map::BLANKS.iter().enumerate() {
        let key = r.item_key(id);
        r.item_part(key, blank_map::Blank(i));
    }
}

pub fn player_died(host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
    charms::died(host, event.player);
}

pub fn player_respawned(host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
    charms::respawned(host, event.player);
}

pub fn player_tick_post(host: &mut dyn ServerHost, event: &mut PlayerTickPostEvent) {
    magnet::tick(host, event.player);
    ore_meter::tick(host, event.player);
    scepter_life::tick(host, event.player);
    charms::tick(host, event.player);
    crumble::tick(host, event.player);
    twilight_bolt::tick(host, event.player);
    zombie_scepter::held(host, event.player);
    map_view::tick(host, event.player);
}

pub fn projectile_impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    twilight_bolt::impact(host, event);
}

pub fn living_incoming_damage(event: &mut LivingIncomingDamageEvent<'_>) {
    armour::hurt(event);
}

pub fn server_tick(host: &mut dyn ServerHost) {
    armour::tick(host);
}

pub fn entity_tick_post(host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
    zombie_scepter::ticked(host, event);
}

pub fn living_drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
    zombie_scepter::drops(host, event)
}

pub fn living_experience_drop(
    host: &mut dyn ServerHost,
    event: &mut LivingExperienceDropEvent<'_>,
) -> Flow {
    zombie_scepter::experience(host, event)
}

pub fn living_death(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) -> bool {
    if event.kind != "minecraft:player" {
        return false;
    }
    if charms::saves(host, event.entity) {
        return true;
    }
    charms::keep(host, event.entity);
    false
}
