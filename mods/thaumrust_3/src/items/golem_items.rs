//! The golem animation cores and accessories as items: which core or accessory an item is, the core's tooltip
//! and the accessory's name (`ItemGolemCore`, `ItemGolemDecoration`). Fitting is `golems::state`'s.

use crate::golems::state::{Accessory, Core};

/// The item's name in the mod's namespace.
pub const fn core_item_name(core: Core) -> &'static str {
    match core {
        Core::Basic => "golem_animation_core_basic",
        Core::Speed => "golem_animation_core_speed",
        Core::Intelligence => "golem_animation_core_intelligence",
        Core::Perception => "golem_animation_core_perception",
        Core::Strength => "golem_animation_core_strength",
    }
}

pub fn core_from_item_name(name: &str) -> Option<Core> {
    Core::ALL.into_iter().find(|&c| core_item_name(c) == name)
}

/// The line under a core item's name; a placed golem's item words it differently (`Core::tooltip`).
pub const fn core_tooltip(core: Core) -> &'static str {
    match core {
        Core::Basic => "Basic",
        Core::Speed => "Speed",
        Core::Intelligence => "Intelligence",
        Core::Perception => "Perception",
        Core::Strength => "Strength",
    }
}

/// The name an accessory item shows.
pub fn accessory_display_name(accessory: Accessory) -> String {
    format!("Accessory: {}", accessory.name())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::golems::state::{Accessories, GolemKind};

    fn lang() -> serde_json::Value {
        serde_json::from_str(include_str!(
            "../../content/assets/thaumrust_3/lang/en_us.json"
        ))
        .unwrap()
    }

    #[test]
    fn each_core_item_is_its_saved_number_and_says_its_name() {
        let items = [
            ("golem_animation_core_basic", 0, "Basic"),
            ("golem_animation_core_speed", 1, "Speed"),
            ("golem_animation_core_intelligence", 2, "Intelligence"),
            ("golem_animation_core_perception", 3, "Perception"),
            ("golem_animation_core_strength", 4, "Strength"),
        ];
        for (item, number, line) in items {
            let core = core_from_item_name(item).unwrap();
            assert_eq!(core as i16, number);
            assert_eq!(core_tooltip(core), line);
            assert_eq!(
                lang()[format!("item.thaumrust_3.{item}")],
                "Golem Animation Core"
            );
        }
        assert_eq!(core_from_item_name("golem_top_hat"), None);
        assert_eq!(core_from_item_name("golem_animation_core"), None);
    }

    #[test]
    fn each_accessory_item_has_its_letter_and_name() {
        let items = [
            ("golem_top_hat", 'H', "Accessory: Top Hat"),
            ("golem_spectacles", 'G', "Accessory: Spectacles"),
            ("golem_bowtie", 'B', "Accessory: Bowtie"),
            ("golem_fez", 'F', "Accessory: Fez"),
            ("golem_dart_launcher", 'R', "Accessory: Dart Launcher"),
            ("golem_visor", 'V', "Accessory: Visor"),
            ("golem_iron_plating", 'P', "Accessory: Iron Plating"),
        ];
        for (item, letter, name) in items {
            let accessory = Accessory::from_item_name(item).unwrap();
            assert_eq!(accessory.letter(), letter);
            assert_eq!(accessory_display_name(accessory), name);
            assert_eq!(lang()[format!("item.thaumrust_3.{item}")], name);
        }
        assert_eq!(
            Accessory::from_item_name("golem_animation_core_basic"),
            None
        );
    }

    #[test]
    fn all_seven_fit_an_iron_guardian_once_and_are_saved_by_letter() {
        for accessory in Accessory::ALL {
            let mut worn = Accessories::default();
            assert!(worn.fit(GolemKind::IronGuardian, accessory));
            assert!(!worn.fit(GolemKind::IronGuardian, accessory));
            assert_eq!(worn.letters(), accessory.letter().to_string());
            assert_eq!(Accessories::from_letters(&worn.letters()), worn);
        }
    }
}
