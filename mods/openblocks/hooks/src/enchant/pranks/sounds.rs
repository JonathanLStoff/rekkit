//! Stub for `enchant::pranks::sounds`: no behaviour yet.

use mod_api::{Registrar, RegistrationContext};

use crate::enchant::registry::Actions;

pub const PRANKS: Actions = &[];

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}
