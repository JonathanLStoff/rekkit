//! Nothing hurts a luggage (`EntityLuggage.isEntityInvulnerable`), the void included. Only `/kill`
//! removes it, which the original's game did not have.

use mod_api::EntityInvulnerabilityCheckEvent;

use super::mob::KIND;

pub fn entity_invulnerability_check(event: &mut EntityInvulnerabilityCheckEvent<'_>) {
    if event.kind == KIND {
        event.invulnerable = event.source.damage_type != "minecraft:generic_kill";
    }
}
