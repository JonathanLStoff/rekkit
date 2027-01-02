mod burner;
mod engine;
mod fabricator;
mod fueller;
mod link;
mod look;
mod options;
mod sparks;
mod strainer;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct PowerConverters;

#[mod_api::horizon_mod]
impl mod_api::Hooks for PowerConverters {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        engine::register(r);
        link::register(r);
        fabricator::register(r);
        burner::register(r);
        fueller::register(r);
        sparks::register(r);
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        sparks::animate_tick(host, event);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        options::register_config(event);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        options::read_config(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        options::read_config(event.config);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }
}
