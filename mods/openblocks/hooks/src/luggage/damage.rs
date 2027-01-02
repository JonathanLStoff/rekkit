use mod_api::EntityInvulnerabilityCheckEvent;

use super::mob::KIND;

pub fn entity_invulnerability_check(event: &mut EntityInvulnerabilityCheckEvent<'_>) {
    if event.kind == KIND {
        event.invulnerable = event.source.damage_type != "minecraft:generic_kill";
    }
}
