mod glue;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct Icbm;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Icbm {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        glue::register(r);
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

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn modify_baking_result(
        &self,
        context: &RegistrationContext,
        event: &mut ModifyBakingResultEvent<'_, '_>,
    ) {
        glue::camouflage::models_baked(context, event.models);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        glue::explosive::fly(host, event);
        glue::effects::entity_tick_pre(host, event);
        glue::disrupter::entity_tick_pre(host, event);
        glue::minecart::entity_tick_pre(host, event);
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        glue::machine::seat_joined(host, event);
        let drop = event.kind == "minecraft:item" && !event.loaded_from_disk;
        if drop && glue::minecart::joined(host, event.entity) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => glue::minecart::interact(host, event)
                .or_else(|| glue::tracker::interact(host, event)),
            HostSide::Client(_) => None,
        }
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent) -> Flow {
        if let HostSide::Server(host) = host {
            glue::camouflage::sneak_wrench(host, event);
        }
        Flow::Continue
    }

    fn player_tick_pre(&self, host: HostSide, event: &mut PlayerTickPreEvent) {
        if let HostSide::Server(host) = host {
            glue::tracker::player_tick(host, event.player.uuid());
            glue::designators::player_tick(host, event.player);
        }
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::explosive::tick(host, event.level);
            glue::blast::tick(host, event.level);
            glue::movers::tick(host, event.level);
            glue::machine::tick(host, event.level);
            glue::machine::free_seats(host, event.level);
            glue::launcher::tick(host, event.level);
            glue::contraption::tick(host, event.level);
        }
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        glue::protection::register_commands(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if glue::protection::run_command(host, event.command) {
            event.cancelled = true;
        }
        Flow::Continue
    }

    fn level_unload(&self, _: &mut dyn ServerHost, event: &mut LevelUnloadEvent) {
        glue::protection::forget();
        glue::blast::forget(event.dimension);
        glue::movers::forget(event.dimension);
        glue::radar::forget(event.dimension);
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        match glue::field::key(host, event.key) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        match glue::field::typed(host, event.c) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn render_non_living_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut RenderNonLivingPreEvent<'_>,
    ) -> Flow {
        match rekkit_hooks::lit::draw(event) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn client_player_logging_out(
        &self,
        _: &mut dyn ClientHost,
        _: &mut ClientPlayerLoggingOutEvent,
    ) {
        rekkit_hooks::lit::forget();
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        glue::field::send(host);
    }
}
