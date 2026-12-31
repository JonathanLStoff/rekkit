//! RustyRails on the engine: tracks, machines and trains run by the `rail` crate's rules.

mod glue;

use mod_api::*;

#[derive(Default)]
pub struct RustyRails;

#[mod_api::horizon_mod]
impl mod_api::Hooks for RustyRails {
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

    fn level_tick_post(&self, host: HostSide, event: &mut LevelTickPostEvent) {
        if let HostSide::Server(host) = host {
            glue::tick(host, event);
        }
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        if event.kind.ends_with("minecart")
            && let Some(cart) = host.entity(event.entity)
        {
            glue::carts::meet(host, cart);
            glue::carts::before(host, cart);
            glue::locomotive::sets_off(host, cart);
            glue::cart_kinds::before_tick(host, cart, event.dimension);
        }
        Flow::Continue
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        if event.kind.ends_with("minecart")
            && let Some(cart) = host.entity(event.entity)
        {
            glue::carts::meet(host, cart);
        }
        let drop = event.kind == "minecraft:item" && !event.loaded_from_disk;
        if drop
            && (glue::cart_kinds::joined(host, event.entity)
                || glue::locomotive::joined(host, event.entity))
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn entity_interact(
        &self,
        host: HostSide,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => match glue::crowbar::interact(host, event) {
                Some(answer) => Some(answer),
                None => glue::tools::glass_cart(host, event)
                    .or_else(|| glue::cart_kinds::interact(host, event))
                    .or_else(|| glue::locomotive::interact(host, event)),
            },
            HostSide::Client(_) => None,
        }
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        glue::cart_menus::clicked(host, event.uuid, event.window, event.slot, event.button);
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        glue::cart_menus::closed(host, event.uuid, event.window);
    }

    fn loot_table_load(&self, context: &dyn DataLoadContext, event: &mut LootTableLoadEvent<'_>) {
        glue::loot::loot_table_load(context, event);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        glue::tools::tooltip(host, event);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::stopped();
    }
}
