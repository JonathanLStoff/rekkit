//! The crystal's special item model.

use mod_api::*;

/// Attaches this module's parts.
pub fn register(_: &mut dyn Registrar) {}

/// The special item model types the mod draws.
pub fn register_special_model_renderer(
    _: &RegistrationContext,
    _: &mut RegisterSpecialModelRendererEvent<'_>,
) {
}
