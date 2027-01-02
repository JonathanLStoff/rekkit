//! Example Mod on Horizon 26.4.1 (`mod_api::Hooks`): demonstrates registering a mod crate with
//! `rekkit_hooks` and handling `example_mod:`-namespaced item tooltips cleanly.

use mod_api::*;
use rekkit_hooks::logging;

#[derive(Default)]
pub struct ExampleModHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ExampleModHooks {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Without this and `write_down`, no `log::` line of the mod reaches the game's log.
        logging::register();
        // A recipe `type` of the mod's own: without both, the game skips `recipe/ender_tune.json`.
        r.register_recipe_type(ex::ExampleMod::RECIPE_TYPE_TUNE);
        r.register_raw_recipe_serializer(
            ex::ExampleMod::RECIPE_TYPE_TUNE,
            ex::ExampleMod::RECIPE_TYPE_TUNE,
        );
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = event.stack.item().id(host);
        if id == ex::ExampleMod::BLOCK_ENDER_CHEST || id == ex::ExampleMod::ITEM_ENDER_POUCH {
            event.lines.push((
                Text::literal("Frequency: White / White / White"),
                0xFFAA_AAAA, // the top byte is the opacity: 0xAA_AAAA would draw nothing
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::__private::part_tests::install_parts_fixture;
    use mod_api::testing::with_mods;

    /// One refusal at registration ("Mod parts refused") stops the game, such as a part attached twice.
    #[test]
    fn nothing_the_mod_registers_is_refused() {
        let mods = || vec![ModEntry::new("example_mod", Box::new(ExampleModHooks))];
        let installed = with_mods(mods().into(), || install_parts_fixture(&mods()));
        assert_eq!(installed, Ok(()));
    }
}
