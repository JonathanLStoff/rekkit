use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct DimensionalAnchors;

#[mod_api::horizon_mod]
impl mod_api::Hooks for DimensionalAnchors {
    fn register(&self, _: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }
}
