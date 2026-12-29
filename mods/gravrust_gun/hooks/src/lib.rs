//! GravRust Gun on the engine, run by the `gravity` crate's rules.
//!
//! Each hook only forwards to the module that owns it; the behaviour goes there.

mod block_look;
mod crossing;
mod flying_block;
mod gun;
mod held;
mod held_gun;
mod held_model;
mod held_pose;
mod hold;
mod keys;
mod kick;
mod lightning;
mod logging;
mod pull;
mod replaced;
mod settings;
mod spiders;
mod targeting;
mod thrown;
mod travel;
mod zombies;

use mod_api::*;

#[derive(Default)]
pub struct GravityGun;

#[mod_api::horizon_mod]
impl mod_api::Hooks for GravityGun {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        rekkit_hooks::logging::register();
        targeting::register(r, ctx);
        flying_block::register(r, ctx);
        gun::register(r, ctx);
        keys::register(r, ctx);
        travel::register(r, ctx);
    }

    fn register_configs(&self, _: HostSide<'_>, event: &mut RegisterConfigsEvent<'_>) {
        settings::register_configs(event);
    }

    fn config_loading(&self, _: HostSide<'_>, event: &mut ConfigLoadingEvent<'_>) {
        settings::read(event.config);
    }

    fn config_reloading(&self, _: HostSide<'_>, event: &mut ConfigReloadingEvent<'_>) {
        settings::read(event.config);
    }

    fn play_sound(&self, _: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        settings::play_sound(event);
    }

    fn client_click_input(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        keys::client_click_input(host, event);
        held_gun::client_click_input(host, event)
    }

    fn left_click_block(&self, host: &mut dyn ServerHost, event: &mut LeftClickBlockEvent) -> Flow {
        held_gun::left_click_block(host, event)
    }

    fn attack_entity(&self, host: &mut dyn ServerHost, event: &mut AttackEntityEvent<'_>) -> Flow {
        held_gun::attack_entity(host, event)
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        held_gun::right_click_block(host, event)
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        held_gun::right_click_item(host, event)
    }

    fn entity_interact(
        &self,
        host: HostSide,
        _: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        held_gun::entity_interact(host)
    }

    fn get_arm_pose(
        &self,
        host: &dyn ClientHost,
        event: &mut GetArmPoseEvent<'_>,
    ) -> Option<ArmPose> {
        held_pose::get_arm_pose(host, event)
    }

    fn should_cause_reequip_animation_in_slot(
        &self,
        host: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationInSlotEvent<'_>,
    ) {
        held_pose::reequip(host, event);
    }

    fn render_hand(&self, host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> Flow {
        let flow = held_pose::render_hand(host, event);
        kick::render_hand(host, event);
        flow
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        keys::client_tick(host);
        held_pose::client_tick(host);
        kick::client_tick(host);
        block_look::client_tick(host);
    }

    fn render_non_living_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderNonLivingPreEvent<'_>,
    ) -> Flow {
        block_look::render_non_living_pre(event);
        Flow::Continue
    }

    fn item_model_property(&self, _: &dyn ClientHost, event: &mut ItemModelPropertyEvent<'_>) {
        held_model::item_model_property(event);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        held_gun::item_tooltip(host, event);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        hold::server_tick(host, event);
        settings::check_names(host);
        rekkit_hooks::logging::write_down(host);
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            hold::level_tick_post(host, event.level);
            // After whatever moves the blocks in flight.
            block_look::level_tick(host, event.level);
        }
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        hold::entity_tick_listened(event);
        zombies::entity_tick_listened(event);
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        zombies::entity_tick_pre(host, event);
        hold::entity_tick_pre(host, event)
    }

    fn entity_struck_by_lightning(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityStruckByLightningEvent,
    ) -> Flow {
        lightning::entity_struck_by_lightning(host, event);
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        block_look::entity_join_level(host, event)
    }

    fn entity_travel_to_dimension(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTravelToDimensionEvent<'_>,
    ) -> Flow {
        if block_look::is_ours(event.entity) {
            return Flow::Cancel;
        }
        travel::entity_travel_to_dimension(host, event)
    }

    fn player_changed_dimension(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerChangedDimensionEvent<'_>,
    ) {
        travel::player_changed_dimension(event);
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        travel::player_logged_out(host, event);
    }

    fn server_started(&self, host: &mut dyn ServerHost, _: &mut ServerStartedEvent) {
        replaced::server_started(host);
        spiders::server_started();
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        travel::server_stopping(host);
        rekkit_hooks::logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        held::server_stopped();
        flying_block::server_stopped();
        spiders::server_stopped();
        block_look::server_stopped();
        logging::server_stopped();
    }
}
