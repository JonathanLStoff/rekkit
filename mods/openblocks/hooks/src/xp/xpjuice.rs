//! Makes XP juice known to the engine. Its sprite, light and bucket are in the content's
//! `horizon/fluid/xpjuice.json`.

use mod_api::{Registrar, RegistrationContext};
use ox::xp::xpjuice::NAME;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.declare_fluid(NAME);
}
