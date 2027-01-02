mod glue;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct ForustryHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ForustryHooks {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        glue::register(r);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        rekkit_hooks::clicks::block_goes_first(host, event)
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        glue::trees::server_tick(host);
        glue::mail::settle(host);
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn player_destroy_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyItemEvent<'_>,
    ) {
        glue::items::tool_broke(host, event);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        glue::mail::register_commands(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        glue::mail::run_command(host, event);
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        glue::items::tooltip(host, event);
        glue::bees_items::tooltip(host, event);
        glue::bees_book::tooltip(host, event);
        glue::bees_tools::tooltip(host, event);
        glue::bags::tooltip(host, event);
        glue::mail::tooltip(host, event);
        glue::soldering::tooltip(host, event);
    }

    fn living_entity_use_item_finish(
        &self,
        host: HostSide,
        event: &mut LivingEntityUseItemFinishEvent<'_>,
    ) {
        if let HostSide::Server(host) = host {
            glue::soldering::drunk(host, event.stack);
        }
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        glue::mail::clicked(host, event);
    }

    fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        glue::bags::closed(event.uuid, event.window);
        glue::bees_tools::closed(event.uuid, event.window);
        glue::soldering::closed(event.uuid, event.window);
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        rekkit_hooks::clicks::menu_opened(host, event);
        glue::bags::busy(event.player, true);
    }

    fn player_container_close(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerContainerCloseEvent<'_>,
    ) {
        glue::bags::busy(event.player, false);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        glue::mail::logged_in(host, event.player);
    }

    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        glue::bags::picked_up(host, event);
    }

    fn block_changed_by(&self, level: &dyn LevelHost, event: &mut BlockChangedByEvent<'_>) {
        glue::mail::block_changed(level, event);
    }

    fn use_item_on_block(&self, host: HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        glue::mail::use_item_on_block(&host, event)
    }

    fn entity_mount(&self, host: &mut dyn ServerHost, event: &mut EntityMountEvent<'_>) -> Flow {
        glue::bees_carts::entity_mount(host, event)
    }

    fn vehicle_destroy(&self, host: &mut dyn ServerHost, event: &mut VehicleDestroyEvent<'_>) {
        glue::bees_carts::vehicle_destroy(host, event);
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        flow(glue::mail::typed(host, event.c))
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        flow(glue::mail::key(host, event.key))
    }

    fn mod_container_viewers(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ModContainerViewersEvent<'_>,
    ) {
        glue::trees_chests::lid(host, event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        glue::mail::client_tick(host);
        glue::trees::client_tick(host);
    }

    fn gui_layer_post(&self, _: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        if event.layer == "minecraft:hotbar" {
            glue::mail::hud(&mut *event.draw);
        }
    }

    fn block_drops(&self, level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        if level.state_block(event.state) == Some("forustry:candle") {
            glue::bees_candle::drops(level, event);
        }
        Flow::Continue
    }

    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        glue::bees_candle::tints(event);
        glue::trees::tints(event);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::trees::forget();
        glue::butterflies::forget();
        glue::bees_carts::forget();
        glue::mail::forget();
        glue::bags::forget();
        glue::bees_tools::forget();
        glue::soldering::forget();
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        glue::bees_carts::entity_tick_pre(host, event);
        Flow::Continue
    }

    fn entity_leave_level(&self, host: &mut dyn ServerHost, event: &mut EntityLeaveLevelEvent<'_>) {
        glue::bees_carts::left(host, event);
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        glue::butterflies::living_drops(host, event)
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => {
                glue::villagers::interact(host, event);
                glue::bees_carts::interact(host, event)
                    .or_else(|| glue::butterflies::entity_interact(HostSide::Server(host), event))
            }
            client => glue::butterflies::entity_interact(client, event),
        }
    }

    fn register_villager_professions(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterVillagerProfessionsEvent<'_>,
    ) {
        glue::villagers::professions(&mut *event.professions);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        glue::butterflies::register_entity_renderers(event);
    }

    fn register_entity_render_state_modifiers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderStateModifiersEvent<'_>,
    ) {
        glue::butterflies::register_entity_render_state_modifiers(event);
    }
}

fn flow(taken: bool) -> Flow {
    if taken { Flow::Cancel } else { Flow::Continue }
}
