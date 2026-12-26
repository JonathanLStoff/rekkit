//! Thermal Expansion on the engine: the item machines run by the `thermal` crate's rules.

mod glue;

use mod_api::*;

#[derive(Default)]
pub struct ThermalExpansion;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ThermalExpansion {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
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

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::stopped();
    }
}
