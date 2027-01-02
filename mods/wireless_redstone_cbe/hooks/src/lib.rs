pub mod options;

mod bolts;
mod items;
mod jam;
mod map;
mod plate_look;
mod plates;
mod rep;
mod screen;
mod sniffer;
mod tracker;
mod world;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct WirelessRedstoneCbe;

#[mod_api::horizon_mod]
impl mod_api::Hooks for WirelessRedstoneCbe {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        plates::register(r);
        plate_look::register(r);
        world::register(r);
        jam::register(r);
        bolts::register(r);
        screen::register(r);
        items::register(r);
        sniffer::register(r);
        map::register(r);
        tracker::register(r);
        rep::register(r);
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
