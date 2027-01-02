//! Not Enough Items on the engine: it reads the client's state, lets the `not_enough_items` crate decide and draws the result.

mod glue;

use glue::{buttons, enchant, net, options, overlays, panel, recipes, state, transfer};
use mod_api::*;

#[derive(Default)]
pub struct NotEnoughItems;

fn flow(cancel: bool) -> Flow {
    if cancel { Flow::Cancel } else { Flow::Continue }
}

#[mod_api::horizon_mod]
impl mod_api::Hooks for NotEnoughItems {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        glue::register(r);
        panel::register_keys(r);
        net::register(r);
        enchant::register_keys(r);
        overlays::register_keys(r);
        enchant::register(r);
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        panel::drain(host);
        recipes::fill(host);
        net::flush(host);
        enchant::flush(host);
        overlays::tick(host);
        transfer::flush(host);
    }

    fn client_resources_reloaded(
        &self,
        host: &mut dyn ClientHost,
        _: &mut ClientResourcesReloadedEvent,
    ) {
        panel::rebuild(host);
    }

    fn recipes_received(&self, host: &mut dyn ClientHost, _: &mut RecipesReceivedEvent<'_>) {
        panel::rebuild(host);
        recipes::rebuild(host);
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        panel::frame(host, event.batch);
        if state::open().is_none() {
            recipes::close();
            enchant::close();
        } else if recipes::viewing() {
            recipes::gui_render_post(host, event);
        } else {
            buttons::draw(host, event);
            enchant::gui_render_post(host, event);
        }
        options::draw(host, event);
    }

    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        overlays::render(host, event);
    }

    fn screen_render_post(&self, _: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        state::see(event.screen);
    }

    fn screen_init_post_v2(&self, _: &dyn ClientHost, event: &mut ScreenInitPostV2Event<'_>) {
        state::see(event.screen);
    }

    fn screen_closing(&self, _: &dyn ClientHost, _: &mut ScreenClosingEvent<'_>) {
        state::close();
        recipes::close();
        enchant::close();
    }

    fn screen_exclusion_areas(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenExclusionAreasEvent<'_>,
    ) {
        state::see(event.screen);
        panel::exclusions(event.areas);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        state::see(event.screen);
        let mouse = event.screen.mouse;
        if options::click(host, mouse, event.button as u8) {
            return Flow::Cancel;
        }
        if recipes::over(mouse) {
            state::ui(|ui| ui.focused = false);
            return recipes::screen_mouse_button_pressed_pre(host, event);
        }
        // The view covers the container: a press beside it reaches the panel only.
        let viewing = recipes::viewing();
        if !viewing && enchant::press(host, event.button, mouse) {
            return Flow::Cancel;
        }
        flow(
            (!viewing && buttons::click(host, mouse, event.button as u8))
                || panel::press(host, event.button, event.modifiers, mouse)
                || viewing
                || transfer::press(host, event.button, event.modifiers),
        )
    }

    fn screen_mouse_button_released_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        state::see(event.screen);
        flow(panel::release() | enchant::release() || recipes::viewing())
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        state::see(event.screen);
        flow(
            panel::scroll(event.screen.mouse, event.scroll)
                || recipes::viewing()
                || transfer::scroll(host, event.scroll[1]),
        )
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        state::see(event.screen);
        if options::key(event.key) {
            return Flow::Cancel;
        }
        let viewing = recipes::viewing();
        if viewing && !state::ui(|ui| ui.focused) && recipes::key(host, event) {
            return Flow::Cancel;
        }
        if !viewing && enchant::key(host, event) {
            return Flow::Cancel;
        }
        flow(panel::key(host, event.key, event.modifiers) || viewing)
    }

    fn screen_char_typed_pre(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        state::see(event.screen);
        flow(panel::typed(event.c, event.field.is_none()))
    }

    /// Every recipe goes to the clients: they look them up.
    fn datapack_sync(&self, host: &mut dyn ServerHost, event: &mut DatapackSyncEvent<'_>) {
        event
            .recipe_types
            .extend(host.recipe_types().iter().cloned());
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        net::on_login(host, event.player);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent) {
        net::server_tick(host);
    }
}
