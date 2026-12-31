use mod_api::*;
use rekkit_hooks::logging;

mod ground;
mod grow;
mod legend_oak;
mod palette;
mod plants;
mod quarter;
mod region;
mod scarecrow;
mod turner;
mod worldgen;

#[derive(Default)]
pub struct ExtrabiomesXlHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ExtrabiomesXlHooks {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        logging::register();
        region::declare(r);
        worldgen::register(r);
        legend_oak::register(r);
        grow::register(r);
        plants::register(r);
        ground::register(r);
        quarter::register(r);
        turner::register(r);
        scarecrow::register(r);
    }

    fn register_entity_renderers(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterEntityRenderersEvent<'_>,
    ) {
        scarecrow::model::register_entity_renderers(event);
    }

    fn register_block_tint_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterBlockTintSourcesEvent<'_>,
    ) {
        plants::tints(event);
    }

    fn entity_tick_listened(&self, _: &mut dyn ServerHost, event: &mut EntityTickListenedEvent) {
        event.listened = true;
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
        scarecrow::entity::ticked(host, event);
    }

    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        scarecrow::living_drops(host, event)
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }
}
