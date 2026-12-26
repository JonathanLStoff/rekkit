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
}
