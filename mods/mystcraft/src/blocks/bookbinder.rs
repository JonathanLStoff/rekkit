use rekkit_core::inventory::{Inventory, ItemStack};

pub const HARDNESS: f32 = 2.0;
pub const RESISTANCE: f32 = 2.0;

pub fn drops(inventory: &Inventory) -> Vec<ItemStack> {
    inventory.slots.iter().flatten().cloned().collect()
}
