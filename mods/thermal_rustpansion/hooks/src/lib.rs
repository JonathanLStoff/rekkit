//! Thermal Rustpansion on the engine: the item machines run by the `thermal` crate's rules.

mod glue;

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct ThermalExpansion;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ThermalExpansion {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        // Without this and `write_down`, no `log::` line of the mod reaches the game's log.
        logging::register();
        glue::register(r);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        glue::fluids::entity_tick(host, event.entity);
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        glue::bows::joined(host, event);
        Flow::Continue
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        glue::bows::sheared(host, event);
    }

    /// A bucket that a block just filled or emptied is not used in the air too: it would pour out what it took.
    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        if let HostSide::Server(host) = host
            && let Some(game) = rekkit_hooks::Game::new(host)
            && game.with_player(event.click.player, None).answered()
        {
            event.cancelled = true;
            *event.cancellation_result = InteractionResult::Success;
        }
        Flow::Continue
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::tools::player_tick(host, event.player);
        }
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        glue::menu_clicked(
            host,
            event.uuid,
            event.window,
            event.slot,
            event.button,
            event.mode,
        );
    }

    fn menu_closed(&self, _: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        glue::menu_closed(event.uuid, event.window);
    }

    fn hears_projectile_impacts(&self, _: &dyn Host, event: &mut HearsProjectileImpactsEvent) {
        event.hears |= glue::hears_projectile_impacts();
    }

    fn projectile_impact(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ProjectileImpactEvent<'_>,
    ) -> Flow {
        glue::projectile_impact(host, event);
        Flow::Continue
    }

    fn prepare_item_craft_result(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareItemCraftResultEvent<'_>,
    ) {
        glue::keeps::result(host, event);
    }

    /// One florb per fluid, after the empty florbs.
    fn build_creative_mode_tab_contents(
        &self,
        _: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab != "thermal_rustpansion:thermal_expansion" {
            return;
        }
        for (fluid, heat, _) in thermal::carried::FLUIDS {
            // `event.items` holds only what mods add, so the empty florb is not in it.
            let florb = rekkit_hooks::game::known_key(thermal::carried::florb_of(heat));
            let Some(mut stack) = florb.and_then(|key| ItemStack::new(key, 1)) else {
                continue;
            };
            // The key glue/carried.rs reads a florb's fluid from.
            let data = [("thermal_rustpansion:fluid".into(), fluid.into())].into();
            rekkit_hooks::bridge::set_custom_data(&mut stack, &data, None);
            event.items.push(stack);
        }
    }

    /// The lights' shade follows their brightness.
    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        glue::lights::register_tint(event);
    }

    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        glue::friends::register_commands(event.commands);
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        if glue::friends::run_command(host, event.command) {
            event.cancelled = true;
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        match glue::names::key(host, event.key) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        match glue::names::typed(host, event.c) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        match glue::names::scrolled(host, event.scroll[1]) {
            true => Flow::Cancel,
            false => Flow::Continue,
        }
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent) {
        glue::names::send(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        glue::stopping(host);
        logging::write_down(host);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::stopped();
    }
}
