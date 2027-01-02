mod boss;
mod creature;
mod devices;
mod dimension;
mod features;
mod fire_jet;
mod grow;
mod items;
mod leaf_tint;
mod leaves;
mod magic_trees;
mod nagastone;
mod plants;
mod portal;
mod structures;
mod terrain;
mod trophy;
mod uncrafting;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct TwilightForest;

#[mod_api::horizon_mod]
impl mod_api::Hooks for TwilightForest {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        dimension::register(r);
        portal::register(r);
        creature::register(r);
        grow::register(r);
        features::register(r);
        items::register(r);
        structures::register(r);
        devices::register(r);
        fire_jet::register(r);
        nagastone::register(r);
        magic_trees::register(r);
        uncrafting::register(r);
        boss::register(r);
        plants::register(r);
        leaves::register(r);
        trophy::register(r);
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        rekkit_hooks::clicks::menu_opened(host, event);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        rekkit_hooks::clicks::block_goes_first(host, event)
    }

    fn register_entity_renderers(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        creature::register_renderers(event);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
        items::server_tick(host);
        plants::server_tick(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
        boss::clear();
        creature::clear();
        items::clear();
        portal::clear();
        devices::clear();
        plants::clear();
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        portal::on_tick(host, event);
        creature::tick(host, event);
        boss::tick(host, event);
        plants::tick(host, event);
        Flow::Continue
    }

    fn entity_leave_level(&self, host: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        if event.kind.starts_with("twilight_forust:") {
            boss::gone(host, event.entity);
            creature::minotaur::forget(event.entity);
        }
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if items::living_death(host, event) {
            return Flow::Cancel;
        }
        if event.kind.starts_with("twilight_forust:") {
            boss::gone(host, event.entity);
        }
        creature::died(host, event);
        Flow::Continue
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        plants::animate_tick(host, event);
        leaves::animate_tick(host, event);
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        if let HostSide::Server(host) = host {
            devices::right_click(host, event);
            magic_trees::right_click(host, event);
            plants::right_click(host, event);
        }
        Flow::Continue
    }

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        plants::left_click_block(host, event)
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind == boss::KIND {
            return boss::interact(host, event);
        }
        creature::interact(host, event)
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        creature::join(host, event);
        Flow::Continue
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
        items::entity_tick_post(host, event);
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        items::living_drops(host, event)
    }

    fn get_equipment_drop_chance(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut GetEquipmentDropChanceEvent<'_>,
    ) {
        boss::drop_chance(event.kind, &mut event.chance);
    }

    fn living_experience_drop(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LivingExperienceDropEvent<'_>,
    ) -> Flow {
        items::living_experience_drop(host, event)
    }

    fn player_died(&self, host: &mut dyn ServerHost, event: &mut PlayerDiedEvent<'_>) {
        items::player_died(host, event);
    }

    fn player_respawned(&self, host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        items::player_respawned(host, event);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            items::player_tick_post(host, event);
        }
    }

    fn living_incoming_damage(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        boss::hurt(event);
        creature::hurt(event);
        items::living_incoming_damage(event);
        Flow::Continue
    }

    fn living_conversion_pre(
        &self,
        _: &mut dyn ServerHost,
        event: &mut LivingConversionPreEvent<'_>,
    ) -> Flow {
        if event.kind.starts_with("twilight_forust:") {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn play_level_sound_at_entity(
        &self,
        host: HostSide,
        event: &mut PlayLevelSoundAtEntityEvent<'_>,
    ) -> Flow {
        creature::sound(host, event)
    }

    fn tags_updated(&self, _: HostSide, event: &mut TagsUpdatedEvent) {
        uncrafting::tags_updated(event);
    }

    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        leaf_tint::tints(event);
    }

    fn register_item_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterItemTintSourcesEvent<'_>,
    ) {
        leaf_tint::register_items(event);
    }

    fn item_tint_source(&self, _: &dyn ClientHost, event: &mut ItemTintSourceEvent<'_>) {
        leaf_tint::item_tint(event);
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        plants::break_block(host, event);
        if items::break_block(host, event) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        devices::break_block(host, event);
        Flow::Continue
    }

    fn item_durability_cancel(
        &self,
        _: &mut dyn ServerHost,
        event: &mut ItemDurabilityCancelEvent<'_>,
    ) -> Flow {
        items::item_durability_cancel(event);
        Flow::Continue
    }

    fn block_drops(&self, _: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        items::block_drops(event);
        devices::drops(event);
        Flow::Continue
    }

    fn player_break_speed(&self, mut host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        devices::break_speed(host.reborrow(), event);
        items::break_speed(host, event);
        Flow::Continue
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        items::attack(host, event);
        boss::attack(host, event);
        Flow::Continue
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        items::projectile_impact(host, event);
        creature::projectile_impact(host, event);
        Flow::Continue
    }
}
