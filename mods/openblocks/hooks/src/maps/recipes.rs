//! The recipes of maps a file alone cannot say: a second copy of a height map, and an empty map of
//! the next scale.

use mod_api::*;
use ox::maps::items::{EMPTY_MAP, HEIGHT_MAP, SCALE};
use ox::maps::recipes::{Cell, clones, resizes};

use super::data;
use super::items::{data_of, id_of, scale_of, with_data};

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let items = Items {
        memory: r.item_key("openblocks:map_memory"),
        empty: r.item_key(EMPTY_MAP),
        map: r.item_key(HEIGHT_MAP),
    };
    r.register_crafting_recipe_serializer("openblocks:map_clone", Clone(items));
    r.register_crafting_recipe_serializer("openblocks:map_resize", Resize(items));
}

#[derive(Clone, Copy)]
struct Items {
    memory: ItemKey,
    empty: ItemKey,
    map: ItemKey,
}

impl Items {
    fn cell(&self, stack: &ItemStack) -> Cell {
        match stack.item() {
            item if item == self.memory => Cell::Memory,
            item if item == self.empty => Cell::Empty(scale_of(stack)),
            item if item == self.map => Cell::Map(id_of(stack).and_then(data::scale)),
            _ => Cell::Other,
        }
    }
}

fn some_of(stack: &ItemStack, count: u32) -> Option<ItemStack> {
    ItemResource::of(stack).to_stack(count)
}

struct Clone(Items);

impl Clone {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let stacks = || grid.cells.iter().flatten();
        if !clones(stacks().map(|stack| self.0.cell(stack))) {
            return None;
        }
        some_of(stacks().find(|stack| stack.item() == self.0.map)?, 2)
    }
}

struct Resize(Items);

impl Resize {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let cells = grid.cells.iter();
        let cells: Vec<_> = cells
            .map(|stack| stack.as_ref().map(|stack| self.0.cell(stack)))
            .collect();
        let (at, scale) = resizes(grid.width as usize, &cells)?;
        let one = some_of(grid.cells[at].as_ref()?, 1)?;
        let mut data = data_of(&one);
        data.insert(SCALE.into(), Tag::Byte(scale as i8));
        with_data(one, data)
    }
}

/// Neither recipe has settings of its own.
macro_rules! kind {
    ($recipe:ty) => {
        impl CraftingRecipeKind for $recipe {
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
    };
}

kind!(Clone);
kind!(Resize);
