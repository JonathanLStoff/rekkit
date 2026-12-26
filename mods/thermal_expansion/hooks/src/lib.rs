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

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        glue::stopped();
    }
}
