//! The recipes a file alone cannot say: what they make depends on what lies in the grid. What stays in
//! the grid is the items' own `crafting_remainder`.

use mod_api::*;
use ox::imaginary::mixing::{self, mix};
use ox::imaginary::recipes::{Cell, Glasses, glasses};

use super::block_entity::IMAGINARY;
use super::eraser::{ERASER, Erasing};
use super::item::{made, read};

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let mixing = Mixing {
        drawing: r.item_key(IMAGINARY),
    };
    let glasses = GlassesRecipe {
        drawing: mixing.drawing,
        paper: r.item_key("minecraft:paper"),
        pencil: r.item_key("openblocks:pencil_glasses"),
        crayon: r.item_key("openblocks:crayon_glasses"),
    };
    let erasing = Erasing {
        eraser: r.item_key(ERASER),
    };
    r.register_crafting_recipe_serializer("openblocks:crayon_mix", mixing);
    r.register_crafting_recipe_serializer("openblocks:crayon_glasses", glasses);
    r.register_crafting_recipe_serializer("openblocks:epic_eraser", erasing);
}

struct Mixing {
    drawing: ItemKey,
}

impl Mixing {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let cells = grid.cells.iter().flatten().map(|stack| {
            let held = read(stack);
            match held.colour {
                Some(colour) if stack.item() == self.drawing => mixing::Cell::Crayon {
                    colour,
                    uses: held.uses,
                },
                _ => mixing::Cell::Other,
            }
        });
        let (colour, uses) = mix(cells)?;
        made(self.drawing, Some(colour), uses)
    }
}

struct GlassesRecipe {
    drawing: ItemKey,
    paper: ItemKey,
    pencil: ItemKey,
    crayon: ItemKey,
}

impl GlassesRecipe {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let cells = grid.cells.iter().flatten().map(|stack| {
            if stack.item() == self.paper {
                return Cell::Paper;
            }
            if stack.item() != self.drawing {
                return Cell::Other;
            }
            let held = read(stack);
            held.colour.map_or(Cell::Pencil, |colour| Cell::Crayon {
                colour,
                uses: held.uses,
            })
        });
        match glasses(cells)? {
            Glasses::Pencil => ItemStack::new(self.pencil, 1),
            Glasses::Crayon(colour) => super::glasses::coloured(self.crayon, colour),
        }
    }
}

/// None of the recipes has settings of its own.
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

kind!(Mixing);
kind!(GlassesRecipe);
kind!(Erasing);
