//! The words for a death when the game itself says none (`CombatTracker.getDeathMessage`): with
//! the death messages switched off it builds no text, but the grave names the cause all the same.

/// Who had a hand in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Nobody,
    /// The harm is nobody's, but someone hurt the dead one shortly before.
    Hunter,
    Killer,
    /// A killer whose thing in hand has a name.
    Armed,
}

/// The middle of the text's name for a kind of harm of the game (`message_id` of its damage
/// type). None for another mod's, whose names cannot be asked for.
fn message_id(harm: &str) -> Option<&'static str> {
    Some(match harm.strip_prefix("minecraft:")? {
        "arrow" => "arrow",
        "bad_respawn_point" => "badRespawnPoint",
        "cactus" => "cactus",
        "campfire" | "in_fire" => "inFire",
        "cramming" => "cramming",
        "dragon_breath" => "dragonBreath",
        "drown" => "drown",
        "dry_out" => "dryout",
        "ender_pearl" | "fall" => "fall",
        "explosion" => "explosion",
        "falling_anvil" => "anvil",
        "falling_block" => "fallingBlock",
        "falling_stalactite" => "fallingStalactite",
        "fireball" => "fireball",
        "fireworks" => "fireworks",
        "fly_into_wall" => "flyIntoWall",
        "freeze" => "freeze",
        "generic" => "generic",
        "generic_kill" => "genericKill",
        "hot_floor" => "hotFloor",
        "in_wall" => "inWall",
        "indirect_magic" => "indirectMagic",
        "lava" => "lava",
        "lightning_bolt" => "lightningBolt",
        "mace_smash" => "mace_smash",
        "magic" => "magic",
        "mob_attack" | "mob_attack_no_aggro" | "mob_projectile" | "spit" | "wind_charge" => "mob",
        "on_fire" | "unattributed_fireball" => "onFire",
        "out_of_world" => "outOfWorld",
        "outside_border" => "outsideBorder",
        "player_attack" => "player",
        "player_explosion" => "explosion.player",
        "sonic_boom" => "sonic_boom",
        "spear" => "spear",
        "stalagmite" => "stalagmite",
        "starve" => "starve",
        "sting" => "sting",
        "sulfur_cube_hot" => "sulfurCubeHot",
        "sweet_berry_bush" => "sweetBerryBush",
        "thorns" => "thorns",
        "thrown" => "thrown",
        "trident" => "trident",
        "wither" => "wither",
        "wither_skull" => "witherSkull",
        _ => return None,
    })
}

/// The name of the text. After the dead one it takes the killer or hunter, and the thing in hand.
pub fn text(harm: &str, by: By) -> String {
    let id = message_id(harm);
    match (id, by) {
        (Some("fall"), By::Nobody) => "death.fell.accident.generic".into(),
        (Some("fall"), By::Hunter) => "death.fell.assist".into(),
        // A bed in the nether: the game's own words end in a link.
        (Some("badRespawnPoint"), _) => "death.attack.explosion".into(),
        // Of a kind nobody knows, but it was someone's.
        (None, By::Killer) => "death.attack.mob".into(),
        (None, By::Armed) => "death.attack.mob.item".into(),
        (id, by) => {
            let id = id.unwrap_or("generic");
            let end = match by {
                By::Nobody | By::Killer => "",
                By::Hunter => ".player",
                By::Armed => ".item",
            };
            format!("death.attack.{id}{end}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_harm_and_whoever_did_it() {
        for (harm, by, expected) in [
            ("minecraft:lava", By::Nobody, "attack.lava"),
            ("minecraft:lava", By::Hunter, "attack.lava.player"),
            ("minecraft:mob_attack", By::Killer, "attack.mob"),
            ("minecraft:player_attack", By::Armed, "attack.player.item"),
            (
                "minecraft:player_explosion",
                By::Killer,
                "attack.explosion.player",
            ),
            ("minecraft:fall", By::Nobody, "fell.accident.generic"),
            ("minecraft:fall", By::Hunter, "fell.assist"),
            ("other:laser", By::Nobody, "attack.generic"),
            ("other:laser", By::Killer, "attack.mob"),
        ] {
            assert_eq!(text(harm, by), format!("death.{expected}"), "{harm}");
        }
    }
}
