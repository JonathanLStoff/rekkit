//! The attribute rows of our living mobs.
//!
//! The engine gives a mod's mob a live attribute map (what its gear adds, `/attribute`, `LivingRef`'s reads) only
//! when the mod declares the mob's row. The values are those of the entity type files, which the packed hooks
//! cannot read; a test compares every one.

use mod_api::*;

/// A mob's name, its template and the attributes it sets.
type Row = (&'static str, &'static str, &'static [(&'static str, f64)]);

const ZOMBIE: &str = "minecraft:zombie";

/// The attributes of a golem without armour or an attack of its own, by its health.
macro_rules! golem {
    ($health:literal) => {
        &[
            ("minecraft:max_health", $health),
            ("minecraft:movement_speed", 0.28),
            ("minecraft:armor", 0.0),
            ("minecraft:step_height", 1.0),
            ("minecraft:follow_range", 32.0),
        ]
    };
}

/// The attributes of an angry zombie, by its health and attack.
macro_rules! angry {
    ($health:literal, $attack:literal) => {
        &[
            ("minecraft:max_health", $health),
            ("minecraft:attack_damage", $attack),
            ("minecraft:armor", 5.0),
            ("minecraft:movement_speed", 0.2875),
            ("minecraft:follow_range", 24.0),
        ]
    };
}

/// Every living mob of ours.
const MOBS: [Row; 12] = [
    ("angry_zombie", ZOMBIE, angry!(25.0, 6.0)),
    ("giant_angry_zombie", ZOMBIE, angry!(60.0, 8.0)),
    (
        "firebat",
        "minecraft:blaze",
        &[
            ("minecraft:max_health", 5.0),
            ("minecraft:attack_damage", 1.0),
            ("minecraft:follow_range", 12.0),
        ],
    ),
    (
        "wisp",
        "minecraft:phantom",
        &[
            ("minecraft:max_health", 22.0),
            ("minecraft:follow_range", 16.0),
        ],
    ),
    ("straw_golem", ZOMBIE, golem!(8.0)),
    ("wood_golem", ZOMBIE, golem!(10.0)),
    ("tallow_golem", ZOMBIE, golem!(10.0)),
    ("clay_golem", ZOMBIE, golem!(15.0)),
    ("advanced_clay_golem", ZOMBIE, golem!(15.0)),
    ("stone_golem", ZOMBIE, golem!(15.0)),
    ("advanced_stone_golem", ZOMBIE, golem!(15.0)),
    (
        "iron_golem_guardian",
        ZOMBIE,
        &[
            ("minecraft:max_health", 40.0),
            ("minecraft:movement_speed", 0.28),
            ("minecraft:armor", 8.0),
            ("minecraft:attack_damage", 4.0),
            ("minecraft:step_height", 1.0),
            ("minecraft:follow_range", 32.0),
        ],
    ),
];

pub fn register(r: &mut dyn Registrar) {
    for (name, template, attributes) in MOBS {
        let attributes = attributes.iter().map(|&(id, base)| (id.to_owned(), base));
        if let Err(error) = r.declare_entity_attributes(name, template, attributes.collect()) {
            log::error!("the attributes of {name} were refused: {error:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::BTreeMap;

    /// Each file of `entity_type/` that sets attributes, by the id of its mob.
    fn files() -> BTreeMap<String, Value> {
        let folder = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content/data/thaumrust_3/horizon/entity_type"
        );
        let paths = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path());
        paths
            .filter_map(|path| {
                let text = std::fs::read_to_string(&path).unwrap();
                let file: Value = serde_json::from_str(&text).unwrap();
                let name = path.file_stem().unwrap().to_str().unwrap();
                file.get("attributes")?;
                Some((format!("thaumrust_3:{name}"), file))
            })
            .collect()
    }

    #[test]
    fn every_mob_with_attributes_has_the_row_of_its_file() {
        let mut files = files();
        for (name, template, attributes) in MOBS {
            let file = files.remove(&format!("thaumrust_3:{name}")).unwrap();
            assert_eq!(file["template"], template, "{name}");
            let set = file["attributes"].as_object().unwrap();
            assert_eq!(set.len(), attributes.len(), "{name}");
            for (id, base) in attributes {
                assert_eq!(set[*id].as_f64(), Some(*base), "{name} {id}");
            }
        }
        assert!(files.is_empty(), "no row for {:?}", files.keys());
    }

    /// The live map adds what is worn to the row, so the row has the zombie's own 5 only.
    #[test]
    fn a_zombies_own_armour_is_five() {
        for name in ["angry_zombie", "giant_angry_zombie"] {
            let (_, template, attributes) =
                MOBS.into_iter().find(|(mob, ..)| *mob == name).unwrap();
            assert_eq!(template, "minecraft:zombie");
            assert!(attributes.contains(&("minecraft:armor", 5.0)));
        }
    }
}
