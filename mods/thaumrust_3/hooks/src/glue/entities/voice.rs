//! The living sound a creature makes as it appears, where the original calls `playLivingSound` itself: a flux event's
//! wisp and a golem just placed. The engine makes the later ones from the entity type's file.

use mod_api::*;

/// The living sound of a creature and its volume, as in its entity type's file. None for a silent one.
fn voice(kind: &str) -> Option<(&'static str, f32)> {
    Some(match kind.strip_prefix("thaumrust_3:")? {
        "wisp" => ("thaumrust_3:wisplive", 0.25),
        "wood_golem" => ("thaumrust_3:golemwood", 0.1),
        "clay_golem" | "stone_golem" | "advanced_clay_golem" | "advanced_stone_golem" => {
            ("thaumrust_3:golemstone", 0.1)
        }
        "straw_golem" => ("minecraft:block.grass.step", 0.3),
        "iron_golem_guardian" => ("thaumrust_3:golemiron", 0.2),
        _ => return None,
    })
}

/// Lets a creature of type `kind` call, at the original's random pitch.
pub fn call(host: &mut dyn ServerHost, level: LevelRef, entity: EntityRef, kind: &str) {
    let Some((sound, volume)) = voice(kind) else {
        return;
    };
    let pitch = level.with_random(host, |r| (r.next_float() - r.next_float()) * 0.2 + 1.0);
    entity.play_sound(host, sound, volume, pitch.unwrap_or(1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    macro_rules! file {
        ($name:literal) => {
            (
                concat!("thaumrust_3:", $name),
                include_str!(concat!(
                    "../../../../content/data/thaumrust_3/horizon/entity_type/",
                    $name,
                    ".json"
                )),
            )
        };
    }

    #[test]
    fn each_calls_as_its_entity_type_says() {
        for (kind, file) in [
            file!("wisp"),
            file!("wood_golem"),
            file!("clay_golem"),
            file!("stone_golem"),
            file!("tallow_golem"),
            file!("straw_golem"),
            file!("advanced_clay_golem"),
            file!("advanced_stone_golem"),
            file!("iron_golem_guardian"),
        ] {
            let sound = voice(kind).map_or("none", |(sound, _)| sound);
            let ambient = format!("\"ambient\": \"{sound}\"");
            assert!(file.contains(&ambient), "{kind}");
            if let Some((_, volume)) = voice(kind) {
                assert!(file.contains(&format!("\"volume\": {volume}")), "{kind}");
            }
        }
        assert_eq!(voice("minecraft:cow"), None);
    }
}
