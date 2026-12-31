pub mod entities;
pub mod items;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct BalkonsWeaponmod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for BalkonsWeaponmod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        entities::register(r);
        items::register(r);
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

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        items::settings::register_configs(event);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        items::settings::read(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        items::settings::read(event.config);
    }

    fn edit_creative_mode_tab_contents(
        &self,
        host: &dyn Host,
        event: &mut EditCreativeModeTabContentsEvent<'_>,
    ) {
        items::edit_creative_tab(host, event);
    }

    fn crafting_recipe_choice(
        &self,
        _: &dyn LoopContext,
        event: &mut CraftingRecipeChoiceEvent<'_>,
    ) {
        items::choose_recipe(event);
    }

    fn prepare_item_craft_result(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareItemCraftResultEvent<'_>,
    ) {
        items::refuse_craft(host, event.result);
    }

    fn prepare_block_craft(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareBlockCraftEvent<'_>,
    ) {
        items::refuse_craft(host, event.result);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        entities::register_entity_renderers(event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        entities::seen::client_tick(host);
    }

    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        entities::shots::draw_tracers(event);
        entities::flail::draw_chains(host, event);
    }

    fn item_model_property(&self, host: &dyn ClientHost, event: &mut ItemModelPropertyEvent<'_>) {
        entities::flail::item_model_property(host, event);
        items::melee::item_model_property(event);
        items::bows::item_model_property(host, event);
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.kind == entities::dummy::DUMMY {
            return entities::dummy::interact(host, event);
        }
        entities::cannon::interact(host, event)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        entities::cannon::attack_entity(host, event);
        Flow::Continue
    }

    fn living_damage_post(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingDamagePostEvent<'_>,
    ) {
        items::melee::living_damage_post(level, event);
        items::fire_rod::living_damage_post(level, event);
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        items::melee::break_block(host, event);
        Flow::Continue
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        match host {
            HostSide::Server(host) => items::melee::break_speed(host, event),
            HostSide::Client(host) => items::melee::break_speed(host, event),
        }
        Flow::Continue
    }

    fn item_attribute_modifier(&self, event: &mut ItemAttributeModifierEvent<'_>) {
        items::melee::attribute_modifier(event);
    }

    fn modify_default_components(
        &self,
        _: &dyn DataLoadContext,
        event: &mut ModifyDefaultComponentsEvent<'_>,
    ) {
        items::melee::modify_default_components(event);
    }

    fn living_entity_use_item_start(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemStartEvent<'_>,
    ) -> Flow {
        items::warhammer::start_using(host, event)
    }

    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        match host {
            HostSide::Server(host) => items::guns::finish_using(host, event),
            HostSide::Client(host) => items::guns::finish_using(host, event),
        }
    }

    fn living_entity_use_item_stop(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemStopEvent<'_>,
    ) -> Flow {
        items::guns::stop_using(host, event);
        Flow::Continue
    }

    fn living_shield_block(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut LivingShieldBlockEvent<'_>,
    ) {
        items::guns::shield_block(level, event);
    }

    fn lightning_strike(
        &self,
        host: &mut dyn ServerHost,
        event: &mut LightningStrikeEvent<'_>,
    ) -> Flow {
        entities::cannon::lightning_strike(host, event);
        Flow::Continue
    }

    fn explosion_prime(&self, _: &mut dyn ServerHost, event: &mut ExplosionPrimeEvent) {
        entities::cannon::explosion_prime(event);
    }

    fn explosion_detonate(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ExplosionDetonateEvent<'_>,
    ) {
        entities::cannon::explosion_detonate(host, event);
    }

    fn player_input(&self, _: &mut dyn ServerHost, event: &mut PlayerInputEvent<'_>) {
        entities::seat::player_input(event.player, event.flags);
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        entities::seat::joined(host, event)
    }

    fn entity_leave_level(&self, host: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        entities::seat::left(host, event);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        items::melee::server_tick(host);
        items::guns::server_tick(host);
        items::dynamite::server_tick();
        items::fire_rod::server_tick(host);
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        entities::projectile::server_stopped();
        entities::seat::server_stopped();
        items::melee::server_stopped();
        items::guns::server_stopped();
        items::dynamite::server_stopped();
        items::fire_rod::server_stopped();
    }
}
