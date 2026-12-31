mod chests;
mod crystal;
mod upgrades;

use mod_api::*;
use rekkit_hooks::logging;

const VANILLA_COPPER: &str = "minecraft:copper_chest";
const OWN_COPPER: &str = "oxidized_chests:copper_chest";

#[derive(Default)]
pub struct OxidizedChests;

#[mod_api::horizon_mod]
impl mod_api::Hooks for OxidizedChests {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        logging::register();
        chests::register(r);
        upgrades::register(r);
    }

    fn mod_container_viewers(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ModContainerViewersEvent<'_>,
    ) {
        chests::lid(host, event);
    }

    fn crafting_recipe_choice(
        &self,
        _: &dyn LoopContext,
        event: &mut CraftingRecipeChoiceEvent<'_>,
    ) {
        let first = event.recipes.get(event.choice as usize);
        if first.is_some_and(|id| id == VANILLA_COPPER)
            && let Some(own) = event.recipes.iter().position(|id| id == OWN_COPPER)
        {
            event.choice = own as u32;
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent<'_>) {
        logging::write_down(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _: &mut ServerStoppingEvent) {
        logging::write_down(host);
    }
}
