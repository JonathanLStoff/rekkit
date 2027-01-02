use mod_api::{Registrar, RegistrationContext};
use ox::xp::xpjuice::NAME;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    r.declare_fluid(NAME);
}
