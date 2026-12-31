//! Ender pearls charge a golden eye (`GoldenEyeRechargeRecipe`).

use mod_api::*;
use ox::eye::recharge::{Cell, recharge};

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let recipe = Recharge {
        eye: r.item_key("openblocks:golden_eye"),
        pearl: r.item_key("minecraft:ender_pearl"),
    };
    r.register_crafting_recipe_serializer("openblocks:golden_eye_recharge", recipe);
}

struct Recharge {
    eye: ItemKey,
    pearl: ItemKey,
}

impl Recharge {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let stacks = || grid.cells.iter().flatten();
        let damage = recharge(stacks().map(|stack| match stack.item() {
            item if item == self.eye => Cell::Eye(stack.damage()),
            item if item == self.pearl => Cell::Pearl,
            _ => Cell::Other,
        }))?;
        let eye = stacks().find(|stack| stack.item() == self.eye)?;
        let mut charged = ItemResource::of(eye).to_stack(1)?;
        charged.set_damage(damage);
        Some(charged)
    }
}

/// It has no settings of its own.
impl CraftingRecipeKind for Recharge {
    type Value = bool;

    fn codec(&self) -> Option<CraftingRecipeCodec<bool>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, _: &str) -> Result<bool, String> {
        Ok(true)
    }

    fn write(&self, _: &bool) -> Result<String, String> {
        Ok("{}".into())
    }

    fn matches(&self, _: &bool, grid: CraftingGrid) -> bool {
        self.craft(&grid).is_some()
    }

    fn assemble(&self, _: &bool, grid: CraftingGrid) -> Option<ItemStack> {
        self.craft(&grid)
    }
}
