//! Example Mod on Horizon 26.4.1 (`mod_api::Hooks`): demonstrates registering a mod crate with
//! `rekkit_hooks` and handling `example_mod:`-namespaced item tooltips cleanly.

use mod_api::*;

#[derive(Default)]
pub struct ExampleModHooks;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ExampleModHooks {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = event.stack.item().id(host);
        if id == ex::ExampleMod::BLOCK_ENDER_CHEST || id == ex::ExampleMod::ITEM_ENDER_POUCH {
            event
                .lines
                .push((Text::literal("Frequency: White / White / White"), 0xAA_AAAA));
        }
    }
}
