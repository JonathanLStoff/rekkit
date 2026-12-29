//! Which model a gun has in the hand: the settings' answers to the two properties that
//! `items/<gun>.json` asks about.

use crate::settings::settings;
use gravity::settings::{ClientSettings, ForcedModel};
use mod_api::*;

/// Asked each time a model is picked, so a saved setting shows at once.
pub fn item_model_property(event: &mut ItemModelPropertyEvent<'_>) {
    if let Some(value) = answer(event.property, || settings().client.clone()) {
        event.value = value;
    }
}

/// `None` for a property that is not the mod's.
fn answer(property: &str, client: impl FnOnce() -> ClientSettings) -> Option<bool> {
    match property {
        "gravrust_gun:custom_model" => Some(client().custom_model),
        // The original asks for Fancy graphics at 0; mods cannot read that preset, and Fancy
        // was its default.
        "gravrust_gun:fancy_model" => Some(client().forced_model != ForcedModel::Simple),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(custom_model: bool, forced_model: ForcedModel) -> ClientSettings {
        ClientSettings {
            custom_model,
            forced_model,
            ..ClientSettings::default()
        }
    }

    #[test]
    fn custom_model_is_the_setting() {
        for on in [true, false] {
            let client = || with(on, ForcedModel::ByGraphics);
            assert_eq!(answer("gravrust_gun:custom_model", client), Some(on));
        }
    }

    #[test]
    fn only_the_forced_simple_model_is_not_fancy() {
        for (forced, fancy) in [
            (ForcedModel::ByGraphics, true),
            (ForcedModel::Simple, false),
            (ForcedModel::Fancy, true),
        ] {
            let client = || with(true, forced);
            assert_eq!(answer("gravrust_gun:fancy_model", client), Some(fancy));
        }
    }

    #[test]
    fn other_properties_are_left_alone() {
        for name in [
            "minecraft:broken",
            "other:custom_model",
            "gravrust_gun:other",
        ] {
            assert_eq!(answer(name, ClientSettings::default), None);
        }
    }
}
