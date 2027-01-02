use mod_api::*;
use rekkit_hooks::logging;

mod bolts;
mod fishing;
mod fluids;
mod lexicon;
mod lexicon_screen;
mod mob_render;
mod mobs;
mod shears;
mod sickle;
mod storage;
mod tools;

#[derive(Default)]
pub struct ThermalFoundation;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ThermalFoundation {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        logging::register();
        storage::register(r);
        mobs::register(r);
        fluids::register(r);
        fishing::register(r);
        lexicon::register(r);
        shears::register(r);
        log::info!("{} registered", tf::ThermalFoundation::MOD_ID);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_pre(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityTickPreEvent<'_>,
    ) -> Flow {
        fluids::entity_tick(host, event.entity);
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        lexicon::stopped();
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        lexicon::keys(host);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            lexicon::player_tick(host, event.player);
        }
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

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        lexicon::closed(host, event.uuid, event.window);
    }

    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        lexicon::picked_up(host, event);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn register_entity_renderers(
        &self,
        _context: &mod_api::RegistrationContext,
        event: &mut mod_api::RegisterEntityRenderersEvent<'_>,
    ) {
        mob_render::register(event);
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        sickle::break_block(host, event);
        Flow::Continue
    }

    fn get_enchantment_level(&self, event: &mut GetEnchantmentLevelEvent<'_>) {
        fishing::enchantment_level(event);
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        tools::joined(host, event);
        Flow::Continue
    }
}
