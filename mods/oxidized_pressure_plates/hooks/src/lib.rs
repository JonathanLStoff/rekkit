//! Oxidized Pressure Plates on the engine: `plate` holds the eight plates and their rules,
//! `shroud` makes the shrouded plates' sprites from the player's resource packs.

mod plate;
mod shroud;

use mod_api::*;

#[derive(Default)]
pub struct OxidizedPressurePlates;

#[mod_api::horizon_mod]
impl mod_api::Hooks for OxidizedPressurePlates {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        plate::register(r);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            plate::tick(host);
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        plate::stopped();
    }

    fn edit_creative_mode_tab_contents(
        &self,
        host: &dyn Host,
        event: &mut EditCreativeModeTabContentsEvent<'_>,
    ) {
        plate::edit_creative_mode_tab_contents(host, event);
    }

    fn register_sprite_sources(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterSpriteSourcesEvent<'_>,
    ) {
        event.sources.push(shroud::SOURCE.into());
    }

    fn sprite_source_read(&self, _: &RegistrationContext, event: &mut SpriteSourceReadEvent<'_>) {
        event
            .output
            .extend(shroud::sprite(event.source, event.config, event.resources));
    }
}
