mod blocks;
mod cards;
mod controller;
mod controller_peripheral;
mod controller_screen;
pub mod machines;
pub mod network;
pub mod reading;
mod sensor;
mod sensor_screen;
mod sensornet_screen;
pub mod settings;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct CcSensors;

#[mod_api::horizon_mod]
impl mod_api::Hooks for CcSensors {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        logging::register();
        settings::register(ctx);
        blocks::register(r, ctx);
        cards::register(r, ctx);
        sensor::register(r, ctx);
        controller::register(r, ctx);
        sensornet_screen::register(r);
    }

    fn right_click_block(&self, mut host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        cards::right_click_block(host.reborrow(), event);
        if !event.cancelled {
            blocks::right_click_block(host, event);
        }
        Flow::Continue
    }

    fn player_container_open(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerContainerOpenEvent<'_>,
    ) {
        sensor::menu_opened(host, event);
    }

    fn player_container_close(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PlayerContainerCloseEvent<'_>,
    ) {
        sensor::menu_closed(event.player);
    }

    fn block_animate_tick(&self, host: &mut dyn ClientHost, event: &mut BlockAnimateTickEvent<'_>) {
        blocks::block_animate_tick(host, event);
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        let taken = sensor_screen::key(host, event.key, event.modifiers)
            || controller_screen::key(host, event.key)
            || sensornet_screen::key(host, event.key, event.modifiers);
        match taken {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        match sensor_screen::typed(host, event.c) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let at = event.screen.mouse;
        let [left, top, ..] = event.screen.rect;
        let on_screen = [at[0] - left, at[1] - top];
        let taken = sensor_screen::press(host, on_screen, event.button)
            || controller_screen::press(host, on_screen, event.button)
            || sensornet_screen::press(host, at, event.button, event.modifiers);
        match taken {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn slot_highlight_draw(
        &self,
        _: &dyn ClientHost,
        event: &mut SlotHighlightDrawEvent<'_>,
    ) -> Flow {
        match sensor_screen::hides_highlight(event.menu, event.slot) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        sensornet_screen::draw(host, event.draw, event.screen.mouse);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        sensor_screen::client_tick(host);
        controller_screen::client_tick(host);
        sensornet_screen::client_tick(host);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        network::server_tick(host);
        sensornet_screen::server_tick();
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        network::server_stopped();
        sensornet_screen::server_stopped();
        sensor::server_stopped();
        controller::server_stopped();
        controller_peripheral::server_stopped();
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        settings::register_configs(event);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        settings::read(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        settings::read(event.config);
    }
}
