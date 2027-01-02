use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct RekkitMaterialsHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for RekkitMaterialsHooks {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        logging::register();
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }
}
