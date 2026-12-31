mod arrays;
mod hats;
mod sky;
mod wrench;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct CompactSolars;

#[mod_api::horizon_mod]
impl mod_api::Hooks for CompactSolars {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        arrays::register(r);
        hats::register(r);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        sky::register_config(event);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        sky::read_config(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        sky::read_config(event.config);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            hats::tick(host);
        }
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }
}
