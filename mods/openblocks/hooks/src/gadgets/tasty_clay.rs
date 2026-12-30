//! Tasty clay, once eaten.

use mod_api::*;
use ox::gadgets::tasty_clay::{EFFECT, eaten};

use super::bricks;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn consume_effect(host: &mut dyn ServerHost, event: &mut ConsumeEffectEvent<'_>) {
    if event.kind == EFFECT
        && let Some(player) = host.acting_player()
    {
        let bricks = eaten(bricks::count(&*host, player));
        bricks::set(host, player, bricks);
    }
}
