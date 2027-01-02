mod buffer;
mod buffer_peripheral;
mod hole;
mod hole_look;
mod options;
mod plain;
mod retrievulator;
mod table;

use mod_api::*;
use rekkit_hooks::{Game, logging};

#[derive(Default)]
pub struct TubeStuff;

#[mod_api::horizon_mod]
impl mod_api::Hooks for TubeStuff {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        let buffer = buffer::register(r);
        buffer_peripheral::register(r, &buffer);
        table::register(r);
        retrievulator::register(r);
        hole::register(r);
        hole_look::register(r);
        plain::register(r);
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

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        buffer::server_stopped();
        hole::server_stopped();
    }

    fn mod_container_viewers(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ModContainerViewersEvent<'_>,
    ) {
        if let Some(level) = host.level(event.dimension) {
            hole::viewers(&Game::at(host, level), event);
        }
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        hole_look::client_tick(host, event);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        hole::client_tick(host);
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if hole::scroll(host, event.scroll[1]) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}
