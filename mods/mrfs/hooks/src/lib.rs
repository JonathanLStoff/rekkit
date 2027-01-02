mod config;
mod defence;
mod fields;
mod frame;
mod front_text;
mod options;
mod passage;
mod projector;
mod projector_screen;
mod security;
mod station;
mod tools;

use mod_api::*;
use rekkit_hooks::logging;

mod camouflage;
mod capacitor;
mod clicks;
mod control;
mod machine_screens;
mod machines;
mod manual;
mod multitool;
mod network;
mod reactor;
mod reactor_field;
mod reactor_screens;

#[derive(Default)]
pub struct Mffs;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Mffs {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        machines::register(r);
        capacitor::register(r);
        projector::register(r);
        defence::register(r);
        control::register(r);
        station::register(r);
        frame::register(r);
        fields::register(r);
        camouflage::register(r);
        tools::register(r);
        multitool::register(r);
        manual::register(r);
        reactor::register(r);
    }

    fn register_configs(&self, _: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        config::register(event);
    }

    fn config_loading(&self, _: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        config::read(event.config);
    }

    fn config_reloading(&self, _: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        config::read(event.config);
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

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        tools::tooltip(host, event);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            tools::player_tick(host, event.player.uuid());
        }
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        tools::interact(host, event)
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        passage::server_tick(host, &event.phase);
        projector::server_tick(host);
        logging::write_down(host);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        passage::client_tick(host);
        capacitor::client_tick(host);
        machine_screens::client_tick(host);
        clicks::client_tick(host);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        let at = event.screen.mouse;
        let [left, top, ..] = event.screen.rect;
        let at = [at[0] - left, at[1] - top];
        match clicks::press(host, at, event.button)
            || capacitor::press(host, at, event.button)
            || machine_screens::press(host, at, event.button)
            || manual::press(host, event.screen.mouse, event.screen.rect, event.button)
        {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        manual::draw(host, event.draw, event.screen.rect);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        network::clear();
        projector::clear();
        logging::write_down(host);
    }
}
