//! Applied Energistics on the engine: it reads the world and runs the `ae` crate's networks.

mod glue;

use glue::{looks, net, pages, windows};
use mod_api::*;

#[derive(Default)]
pub struct AppliedEnergistics;

fn flow(cancel: bool) -> Flow {
    if cancel { Flow::Cancel } else { Flow::Continue }
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for AppliedEnergistics {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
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

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        net::stopped();
        windows::stopped();
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent) {
        windows::tick(host);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        let MenuClickedEvent {
            uuid,
            window,
            slot,
            button,
            mode,
            ..
        } = *event;
        windows::clicked(host, uuid, window, slot, button, mode);
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        windows::closed(host, event.uuid, event.window);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        looks::tooltip(host, event);
        pages::tooltip(host, event.lines);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        pages::tick(host);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        pages::over(host, event.draw);
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        flow(pages::key(host, event.key))
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        flow(pages::typed(host, event.c))
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        flow(pages::scroll(host, event.scroll[1]))
    }
}
