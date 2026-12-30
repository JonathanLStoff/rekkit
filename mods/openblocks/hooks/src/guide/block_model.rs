//! How a guide stands is all in `ox::guide::block_model` and the block state's models: nothing to
//! hook here.

use mod_api::{Registrar, RegistrationContext};

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}
