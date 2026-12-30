//! The epic eraser: what it wipes off an item in the grid, and what is left of it.

use mod_api::*;
use ox::imaginary::eraser::{Cell, wiped, worn};

use super::item::custom_data;

pub const ERASER: &str = "openblocks:epic_eraser";
const LORE: &str = "minecraft:lore";
const CUSTOM_DATA: &str = "minecraft:custom_data";
/// The history the flim flam enchantment hides under the item's name. The original keeps it beside the
/// game's own lore.
const SILLY_LORE: &str = "SillyLore";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let eraser = r.item_key(ERASER);
    r.item_part(eraser, Eraser);
}

struct Eraser;

#[mod_api::horizon_part]
impl ItemPart for Eraser {
    fn crafting_remainder(&self, _: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        let damage = event.stack.damage() as i32;
        *event.remainder = worn(damage).and_then(|damage| {
            let mut left = event.stack.clone();
            left.set_count(1).ok()?;
            left.set_damage(damage as u32);
            Some(left)
        });
    }
}

fn silly(stack: &ItemStack) -> bool {
    let data = custom_data(stack);
    data.is_some_and(|data| matches!(data.get(&SILLY_LORE.into()), Some(Tag::List(_))))
}

fn told(stack: &ItemStack) -> bool {
    let lore = stack.components().is_some_and(|patch| {
        matches!(patch.as_nbt().get(&LORE.into()), Some(Tag::List(lines)) if !lines.is_empty())
    });
    lore || silly(stack)
}

pub struct Erasing {
    pub eraser: ItemKey,
}

impl Erasing {
    pub fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let stacks: Vec<_> = grid.cells.iter().flatten().collect();
        let cells: Vec<_> = stacks
            .iter()
            .map(|stack| {
                if stack.item() == self.eraser {
                    Cell::Eraser
                } else if told(stack) {
                    Cell::Lore
                } else {
                    Cell::Other
                }
            })
            .collect();
        let mut clean = (*stacks.get(wiped(&cells)?)?).clone();
        // The original gives back the whole stack for the one it takes.
        clean.set_count(1).ok()?;
        // Taken out of the changes, not marked as removed: the clean item stacks with new ones.
        let mut patch = clean.components()?.as_nbt().clone();
        patch.remove(&LORE.into());
        if silly(&clean) {
            let mut data = custom_data(&clean).unwrap_or_default();
            data.remove(&SILLY_LORE.into());
            if data.is_empty() {
                patch.remove(&CUSTOM_DATA.into());
            } else {
                patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
            }
        }
        clean.set_components(patch).ok()?;
        Some(clean)
    }
}
