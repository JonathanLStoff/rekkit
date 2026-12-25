//! Crafting that keeps charge (`AdvRecipe`): an electric item made of electric items takes their charge,
//! at most its own capacity. Every such recipe of the original does.

use super::kit;
use ic2::energy::electric_item;
use mod_api::*;
use rekkit_hooks::Game;

/// `prepare_item_craft_result`: an electric result gets the charge of the electric
/// ingredients the grid took, capped at its capacity.
pub fn result(host: &mut dyn ServerHost, event: &mut PrepareItemCraftResultEvent<'_>) {
    let Some(game) = Game::new(host) else {
        return;
    };
    let Some(result) = event.result.as_mut() else {
        return;
    };
    let Some(spec) = electric_item::spec(&game.item_id(result.item())) else {
        return;
    };
    let total: i32 = event
        .inputs
        .iter()
        .flatten()
        .filter(|input| electric_item::spec(&game.item_id(input.item())).is_some())
        .map(kit::charge_of)
        .sum();
    kit::set_charge(result, total.min(spec.max_charge));
}
