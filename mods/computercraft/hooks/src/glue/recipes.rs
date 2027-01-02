//! Recipes that keep what is on their ingredients: floppy disks in new colours, pages bound together.

use super::printer::{COLOURS, TEXT, TITLE};
use super::turtle::{Memory, TURTLE};
use cc::peripherals::{MAX_PAGES, PAGE_HEIGHT};
use cc::turtle::{UPGRADES, fit};
use mod_api::*;
use rekkit_hooks::bridge;
use std::collections::HashMap;

/// `EntitySheep.fleeceColorTable` times 255, by dye.
const FLEECE: [(&str, [i32; 3]); 16] = [
    ("white", [255, 255, 255]),
    ("orange", [216, 127, 51]),
    ("magenta", [178, 76, 216]),
    ("light_blue", [102, 153, 216]),
    ("yellow", [229, 229, 51]),
    ("lime", [127, 204, 25]),
    ("pink", [242, 127, 165]),
    ("gray", [76, 76, 76]),
    ("light_gray", [153, 153, 153]),
    ("cyan", [76, 127, 153]),
    ("purple", [127, 63, 178]),
    ("blue", [51, 76, 178]),
    ("brown", [102, 76, 51]),
    ("green", [102, 127, 51]),
    ("red", [153, 51, 51]),
    ("black", [25, 25, 25]),
];
/// A floppy disk made without a dye.
const UNDYED: i32 = 3_361_970;

pub fn register(r: &mut dyn Registrar) {
    let mut item = |name: &str| r.item_key(name);
    let disk = DiskRecipe {
        disk: item("computercraft:floppy_disk"),
        paper: item("minecraft:paper"),
        redstone: item("minecraft:redstone"),
        dyes: FLEECE.map(|(dye, colour)| (item(&format!("minecraft:{dye}_dye")), colour)),
    };
    let printout = PrintoutRecipe {
        page: item("computercraft:printed_page"),
        pages: item("computercraft:printed_pages"),
        book: item("computercraft:printed_book"),
        paper: item("minecraft:paper"),
        string: item("minecraft:string"),
        leather: item("minecraft:leather"),
    };
    let turtle = TurtleRecipe {
        turtle: item(TURTLE),
        iron: item("minecraft:iron_ingot"),
        chest: item("minecraft:chest"),
        computers: ["computer", "advanced_computer"].map(|c| item(&format!("computercraft:{c}"))),
    };
    let upgrade = UpgradeRecipe {
        turtle: item(TURTLE),
        items: UPGRADES.each_ref().map(|u| item(u.item)),
    };
    r.register_crafting_recipe_serializer("computercraft:turtle", turtle);
    r.register_crafting_recipe_serializer("computercraft:turtle_upgrade", upgrade);
    r.register_crafting_recipe_serializer("computercraft:disk", disk);
    r.register_crafting_recipe_serializer("computercraft:printout", printout);
}

struct DiskRecipe {
    disk: ItemKey,
    paper: ItemKey,
    redstone: ItemKey,
    dyes: [(ItemKey, [i32; 3]); 16],
}

impl DiskRecipe {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let (mut old, mut paper, mut redstone) = (None, false, false);
        let mut dyes = Vec::new();
        for stack in grid.cells.iter().flatten() {
            let item = stack.item();
            if item == self.disk && old.is_none() {
                old = Some(stack.clone());
            } else if item == self.paper && !paper {
                paper = true;
            } else if item == self.redstone && !redstone {
                redstone = true;
            } else {
                dyes.push(self.dyes.iter().find(|(dye, _)| *dye == item)?.1);
            }
        }
        let new = old.is_none() && paper && redstone;
        let dyed = old.is_some() && !paper && !redstone && !dyes.is_empty();
        if !new && !dyed {
            return None;
        }
        let mut disk = old.or_else(|| ItemStack::new(self.disk, 1))?;
        disk.set_count(1).ok()?;
        let mut patch = Compound::default();
        patch.insert("minecraft:dyed_color".into(), Tag::Int(mix(&dyes)));
        disk.apply_components(&patch).ok()?;
        Some(disk)
    }
}

/// The mean of the dyes, as bright as they are on average.
fn mix(dyes: &[[i32; 3]]) -> i32 {
    let count = dyes.len() as i32;
    if count == 0 {
        return UNDYED;
    }
    let mean: [i32; 3] = std::array::from_fn(|i| dyes.iter().map(|d| d[i]).sum::<i32>() / count);
    let bright = |d: &[i32; 3]| d.iter().copied().max().unwrap_or(0);
    let wanted = dyes.iter().map(bright).sum::<i32>() as f32 / count as f32;
    let most = bright(&mean).max(1) as f32;
    let [r, g, b] = mean.map(|c| (c as f32 * wanted / most) as i32);
    r << 16 | g << 8 | b
}

struct PrintoutRecipe {
    page: ItemKey,
    pages: ItemKey,
    book: ItemKey,
    paper: ItemKey,
    string: ItemKey,
    leather: ItemKey,
}

impl PrintoutRecipe {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let (mut string, mut leather, mut printed) = (false, false, false);
        let mut sheets = Vec::new();
        for stack in grid.cells.iter().flatten() {
            let item = stack.item();
            if item == self.page || item == self.pages {
                printed = true;
                sheets.push(bridge::custom_data(stack));
            } else if item == self.paper {
                sheets.push(HashMap::new());
            } else if item == self.string && !string {
                string = true;
            } else if item == self.leather && !leather {
                leather = true;
            } else {
                return None;
            }
        }
        if !string || !printed || sheets.len() < if leather { 1 } else { 2 } {
            return None;
        }
        let title = sheets[0].get(TITLE).cloned().unwrap_or_default();
        let (mut text, mut colours) = (Vec::new(), Vec::new());
        for sheet in &sheets {
            let lines = |key: &str| sheet.get(key).map_or("", String::as_str).split('\n');
            let height = PAGE_HEIGHT as usize;
            let count = lines(TEXT).count().div_ceil(height) * height;
            for (key, all) in [(TEXT, &mut text), (COLOURS, &mut colours)] {
                all.extend(lines(key).chain(std::iter::repeat("")).take(count));
            }
        }
        if text.len() > MAX_PAGES * PAGE_HEIGHT as usize {
            return None;
        }
        let mut data = HashMap::from([
            (TEXT.to_string(), text.join("\n")),
            (COLOURS.to_string(), colours.join("\n")),
        ]);
        if !title.is_empty() {
            data.insert(TITLE.into(), title);
        }
        let mut made = ItemStack::new(if leather { self.book } else { self.pages }, 1)?;
        bridge::set_custom_data(&mut made, &data, None);
        Some(made)
    }
}

/// A turtle keeps the number of the computer in it.
struct TurtleRecipe {
    turtle: ItemKey,
    iron: ItemKey,
    chest: ItemKey,
    computers: [ItemKey; 2],
}

impl TurtleRecipe {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let cells = grid.cells.iter().map(Option::as_ref);
        let cells: Vec<&ItemStack> = cells.collect::<Option<_>>()?;
        if cells.len() != 9 {
            return None;
        }
        let fits = cells.iter().enumerate().all(|(i, stack)| match i {
            4 => self.computers.contains(&stack.item()),
            7 => stack.item() == self.chest,
            _ => stack.item() == self.iron,
        });
        let mut made = ItemStack::new(self.turtle, 1).filter(|_| fits)?;
        let computer = Memory::of(cells[4]);
        computer.write(&mut made);
        Some(made)
    }
}

/// `TurtleUpgradeRecipe`: items left and right of a turtle, in one row.
struct UpgradeRecipe {
    turtle: ItemKey,
    items: [ItemKey; 7],
}

impl UpgradeRecipe {
    fn craft(&self, grid: &CraftingGrid) -> Option<ItemStack> {
        let width = grid.width as usize;
        let mut rows = grid.cells.chunks(width);
        let mut rows = rows.by_ref().filter(|r| r.iter().any(Option::is_some));
        let row = rows.next()?;
        if rows.next().is_some() {
            return None;
        }
        let is_turtle =
            |cell: &Option<ItemStack>| cell.as_ref().is_some_and(|s| s.item() == self.turtle);
        let at = row.iter().position(is_turtle)?;
        let side = |i: Option<usize>| i.and_then(|i| row.get(i)?.as_ref());
        let laid = [side(at.checked_sub(1)), side(Some(at + 1))];
        let count = laid.iter().flatten().count();
        if count == 0 || row.iter().flatten().count() != count + 1 {
            return None;
        }
        let mut sides = [None; 2];
        for (stack, side) in laid.into_iter().zip(&mut sides) {
            let Some(stack) = stack else { continue };
            let item = self.items.iter().position(|item| *item == stack.item())?;
            *side = Some(&UPGRADES[item]);
        }
        let mut memory = Memory::of(row[at].as_ref()?);
        memory.sides = fit(memory.sides, sides)?;
        let mut made = ItemStack::new(self.turtle, 1)?;
        memory.write(&mut made);
        Some(made)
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

kind!(DiskRecipe);
kind!(TurtleRecipe);
kind!(UpgradeRecipe);
kind!(PrintoutRecipe);
