//! The game rule `openblocks:spawn_graves`: whether a dead player gets a grave.
//!
//! The original sets it to true in each world that does not have it. A declared rule does the same:
//! it is true until someone changes it, and the world keeps the change.

use mod_api::*;

/// The rule's name without the mod's, as it is declared.
const NAME: &str = "spawn_graves";
/// The heading of the game rules screen it stands under.
const CATEGORY: &str = "minecraft:player";
const DEFAULT: bool = true;

pub const SPAWN_GRAVES: &str = "openblocks:spawn_graves";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    if let Err(problem) = r.game_rule_bool(NAME, CATEGORY, DEFAULT) {
        log::error!("the game rule {SPAWN_GRAVES} is not declared: {problem:?}");
    }
}

/// Whether graves are to be made; the grave group asks this at each death.
#[allow(
    dead_code,
    reason = "the grave group, which calls it, is not written yet"
)]
pub fn spawn_graves(host: &dyn ServerHost) -> bool {
    value(host.game_rule(SPAWN_GRAVES))
}

#[allow(dead_code, reason = "only `spawn_graves` calls it")]
fn value(rule: Result<GameRuleValue, GameRuleReadError>) -> bool {
    match rule {
        Ok(GameRuleValue::Bool(on)) => on,
        _ => DEFAULT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::part_tests::install_parts_fixture;
    use mod_api::testing::with_mods;
    use std::sync::Mutex;

    /// The mod's own registration, keeping what the engine answered to it.
    struct Declares;

    static ANSWERS: Mutex<Vec<bool>> = Mutex::new(Vec::new());

    #[mod_api::__subscriptions]
    impl Hooks for Declares {
        fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
            register(r, ctx);
            // A second declaration is refused only when the first one stands under this very name.
            let again = r.game_rule_bool(NAME, CATEGORY, DEFAULT);
            let mut answers = ANSWERS.lock().unwrap();
            answers.push(again == Err(GameRuleError::Duplicate));
        }
    }

    #[test]
    fn the_rule_is_declared_as_the_mods_own() {
        assert_eq!(SPAWN_GRAVES, format!("openblocks:{NAME}"));
        let mods = || vec![ModEntry::new("openblocks", Box::new(Declares))];
        let _ = with_mods(mods().into(), || install_parts_fixture(&mods()));
        let answers = ANSWERS.lock().unwrap();
        assert!(!answers.is_empty() && answers.iter().all(|&stands| stands));
    }

    #[test]
    fn a_world_without_the_rule_makes_graves() {
        assert!(value(Err(GameRuleReadError::UnknownRule)));
    }

    #[test]
    fn a_world_that_has_the_rule_keeps_its_value() {
        assert!(!value(Ok(GameRuleValue::Bool(false))));
        assert!(value(Ok(GameRuleValue::Bool(true))));
    }
}
