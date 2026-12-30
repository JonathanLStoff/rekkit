mod glue;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct AdditionalPipes;

#[mod_api::horizon_mod]
impl mod_api::Hooks for AdditionalPipes {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        glue::pipes::register(r);
        glue::screens::register(r);
        glue::tether::register(r);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
        glue::pipes::settle_signals(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::tether::level_tick(host, event.level);
        }
    }

    fn player_logged_in(&self, _: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        glue::tether::joined(event.player);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        glue::screens::clicked(host, event);
    }

    fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        glue::screens::closed(event.uuid, event.window);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::teleport::stopped();
        glue::tether::stopped();
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        glue::tether::key(host);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        glue::tether::outlines(host, event);
    }
}
