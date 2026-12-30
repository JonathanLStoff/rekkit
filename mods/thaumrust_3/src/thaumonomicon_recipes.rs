//! The Thaumonomicon's pages for the arcane worktable, the infusion altar, the crafting table and structures
//! (`GuiResearchRecipe#drawArcaneCraftingPage`, `#drawInfusionCraftingPage`, `#drawCraftingPage`,
//! `#drawCompoundCraftingPage`): which recipe a page shows, where its things stand and when it is stamped.
//!
//! Places are in GUI pixels from [`RECIPE_AT`](crate::thaumonomicon_pages::RECIPE_AT).

use crate::aspects::list::AspectList;
use crate::recipes::arcane::ArcaneForm;
use crate::recipes::book::{GridRecipe, RecipeBook};
use crate::recipes::grid::{GRID_SIZE, Ingredient, Pattern};
use crate::recipes::infusion::InfusionForm;
use crate::research::book::{Kind, Structure, recipe_ids};
use crate::thaumonomicon_pages::Cycle;
use serde_json::Value;

/// From one ingredient to the next, across and down.
const STEP: i32 = 32;
/// The left column of ingredients.
const INGREDIENTS_LEFT: i32 = 16;

/// A part of the overlay picture, `[x, y, width, height]`, and where its corner goes. Drawn at double size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Overlay {
    pub part: [i32; 4],
    pub at: [i32; 2],
}

/// Where things stand on a kind of page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The table under the ingredients, the frame of the result and the sign beside the cost.
    pub pictures: [Overlay; 3],
    pub result_at: [i32; 2],
    pub cost_at: [i32; 2],
    /// The top row of a recipe with a pattern.
    shaped_top: i32,
    /// The top row of a recipe without.
    shapeless_top: i32,
}

const FRAME: [i32; 4] = [20, 3, 16, 16];
const SIGN: [i32; 4] = [68, 76, 12, 12];

const ARCANE: Layout = Layout {
    pictures: [
        Overlay {
            part: [112, 15, 52, 52],
            at: [4, 64],
        },
        Overlay {
            part: FRAME,
            at: [40, 24],
        },
        Overlay {
            part: SIGN,
            at: [76, 28],
        },
    ],
    result_at: [48, 32],
    cost_at: [86, 43],
    shaped_top: 76,
    shapeless_top: 68,
};

const INFUSION: Layout = Layout {
    pictures: [
        Overlay {
            part: [112, 15, 56, 64],
            at: [2, 56],
        },
        Overlay {
            part: FRAME,
            at: [40, 16],
        },
        Overlay {
            part: SIGN,
            at: [76, 20],
        },
    ],
    result_at: [48, 24],
    cost_at: [86, 37],
    shaped_top: 68,
    shapeless_top: 68,
};

/// What an arcane or infusion page shows now.
#[derive(Clone, Copy, Debug)]
pub struct Shown<'a> {
    pub recipe: &'a GridRecipe,
    pub layout: Layout,
}

impl<'a> Shown<'a> {
    /// `None` for a page of another kind, and when no loaded recipe has the key.
    pub fn find(book: &'a RecipeBook, kind: Kind, key: &str, cycle: Cycle) -> Option<Self> {
        let ids = recipe_ids(kind, key)?;
        let layout = match kind {
            Kind::Arcane => ARCANE,
            Kind::Infusion => INFUSION,
            _ => return None,
        };
        let found: Vec<_> = (0..ids.len())
            .filter_map(|index| alternative(book, key, ids, index))
            .filter(|recipe| match recipe {
                GridRecipe::Arcane(_) => kind == Kind::Arcane,
                GridRecipe::Infusion(_) => kind == Kind::Infusion,
            })
            .collect();
        let recipe = *cycle.shown(&found)?;
        Some(Self { recipe, layout })
    }

    pub fn cost_line(&self) -> String {
        let vis = match self.recipe {
            GridRecipe::Arcane(recipe) => recipe.vis,
            GridRecipe::Infusion(recipe) => recipe.vis,
        };
        format!("{vis} vis")
    }

    /// Every ingredient with its place.
    pub fn ingredients(&self) -> Vec<([i32; 2], &'a Ingredient)> {
        let Layout {
            shaped_top,
            shapeless_top,
            ..
        } = self.layout;
        match self.recipe {
            GridRecipe::Arcane(recipe) => match &recipe.form {
                ArcaneForm::Shaped(pattern) => shaped(pattern, shaped_top),
                ArcaneForm::Shapeless(list) => shapeless(list, shapeless_top),
            },
            GridRecipe::Infusion(recipe) => match &recipe.form {
                InfusionForm::Shaped(pattern) => shaped(pattern, shaped_top),
                InfusionForm::Shapeless(list)
                | InfusionForm::ShapelessWithTags {
                    ingredients: list, ..
                } => shapeless(list, shapeless_top),
            },
        }
    }

    /// The aspects an infusion takes; an arcane recipe has none.
    pub fn aspects(&self) -> Option<&'a AspectList> {
        match self.recipe {
            GridRecipe::Arcane(_) => None,
            GridRecipe::Infusion(recipe) => Some(&recipe.aspects),
        }
    }
}

/// The recipe with this place in a page's list. The original numbers the keys of a list (`C_..0`, `C_..1`); warded
/// stone is one recipe there for every colour, and is found here by what it makes.
fn alternative<'a>(
    book: &'a RecipeBook,
    key: &str,
    ids: &[&str],
    index: usize,
) -> Option<&'a GridRecipe> {
    if key.starts_with("C_") {
        return book.grid_recipe_for(&format!("{key}{index}"));
    }
    if ids.len() == 1 {
        return book.grid_recipe_for(key);
    }
    let (_, item) = ids[index].rsplit_once('/')?;
    book.grid_recipe_of(&format!("{}:{item}", crate::MOD_ID))
}

fn cell(column: usize, row: usize, top: i32) -> [i32; 2] {
    [
        INGREDIENTS_LEFT + column as i32 * STEP,
        top + row as i32 * STEP,
    ]
}

fn shaped(pattern: &Pattern, top: i32) -> Vec<([i32; 2], &Ingredient)> {
    let width = pattern.width();
    let cells = pattern.cells().iter().enumerate();
    cells
        .filter_map(|(index, wanted)| {
            Some((cell(index % width, index / width, top), wanted.as_ref()?))
        })
        .collect()
}

fn shapeless(list: &[Ingredient], top: i32) -> Vec<([i32; 2], &Ingredient)> {
    let cells = list.iter().enumerate();
    cells
        .map(|(index, wanted)| (cell(index % GRID_SIZE, index / GRID_SIZE, top), wanted))
        .collect()
}

/// Where each of `count` aspects goes: one row, five of them filling it, fewer in its middle.
pub fn aspects_at(count: usize) -> impl Iterator<Item = [i32; 2]> {
    let count = count as i32;
    (0..count).map(move |index| [12 + 18 * index + (5 - count) * 8, 167])
}

/// A crafting table's recipe on its page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workbench {
    pub title: &'static str,
    /// Where each ingredient goes, in the order of the recipe's own list, which leaves empty cells out.
    pub cells: Vec<[i32; 2]>,
}

impl Workbench {
    /// The recipe type the loaded recipes are asked for.
    pub const TYPE: &'static str = "minecraft:crafting";
    /// The table under the ingredients and the frame of the result.
    pub const PICTURES: [Overlay; 2] = [
        Overlay {
            part: [60, 15, 52, 52],
            at: [4, 64],
        },
        Overlay {
            part: FRAME,
            at: [40, 24],
        },
    ];
    pub const RESULT_AT: [i32; 2] = [48, 32];
    /// The top row, with a pattern or without.
    const TOP: i32 = 76;

    /// From the recipe's file; `None` for a recipe that has neither a pattern nor a list.
    pub fn read(recipe: &Value) -> Option<Self> {
        if let Some(rows) = recipe["pattern"].as_array() {
            let rows = rows.iter().filter_map(Value::as_str).enumerate();
            let cells = rows.flat_map(|(row, symbols)| {
                let symbols = symbols.chars().enumerate();
                let filled = symbols.filter(|(_, symbol)| *symbol != ' ');
                filled.map(move |(column, _)| cell(column, row, Self::TOP))
            });
            return Some(Self {
                title: Kind::Crafting.title(),
                cells: cells.collect(),
            });
        }
        let count = recipe["ingredients"].as_array()?.len();
        let cells = (0..count).map(|index| cell(index % GRID_SIZE, index / GRID_SIZE, Self::TOP));
        Some(Self {
            title: "Workbench (Shapeless)",
            cells: cells.collect(),
        })
    }

    /// The recipe a page shows now. `look_up` finds an id in the loaded recipes: one that a data pack took away has no
    /// turn.
    pub fn find<R: Copy>(
        key: &str,
        cycle: Cycle,
        look_up: impl Fn(&str) -> Option<R>,
    ) -> Option<R> {
        let ids = recipe_ids(Kind::Crafting, key)?;
        let found: Vec<R> = ids.iter().filter_map(|id| look_up(id)).collect();
        cycle.shown(&found).copied()
    }
}

/// What a structure's page has beside the blocks, whose places are [`Structure::placed`]'s.
pub mod structure {
    use super::{Overlay, SIGN, Structure};

    /// A block without an item, and the picture and name that stand for it.
    pub const LAVA: &str = "minecraft:lava";
    pub const LAVA_PICTURE: &str = "block/lava_still";
    pub const LAVA_NAME: &str = "block.minecraft.lava";

    /// The part of the overlay picture that is a post between two layers.
    pub const POST: [i32; 4] = [80, 76, 2, 30];

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Post {
        pub at: [f32; 2],
        /// The nearest corner's post covers the blocks; the others stand behind them.
        pub in_front: bool,
    }

    /// How far the size moves the ground and the cost down.
    fn down(structure: &Structure) -> i32 {
        let [dx, dy, dz] = structure.size.map(|length| length as i32);
        (3 - dx.min(dz)) * 8 + (dx + dz) * 4 + dy * 25
    }

    pub fn ground(structure: &Structure) -> Overlay {
        Overlay {
            part: [0, 72, 64, 44],
            at: [-8, down(structure) - 3],
        }
    }

    /// The sign beside the cost, the cost and its place; none when it is free.
    pub fn cost(structure: &Structure) -> Option<(Overlay, String, [i32; 2])> {
        let line = structure.vis_line()?;
        let down = down(structure);
        let sign = Overlay {
            part: SIGN,
            at: [-5, down + 69],
        };
        Some((sign, line, [5, down + 84]))
    }

    /// The posts at the corners of every layer but the lowest, also where a corner is empty.
    pub fn posts(structure: &Structure) -> Vec<Post> {
        let [dx, dy, dz] = structure.size.map(|length| length as i32);
        let left = 64 - (dx + dz) * 8;
        let top = 116 - dy * 25;
        let mut posts = Vec::new();
        for layer in 0..dy - 1 {
            for k in (0..dz).rev().filter(|k| [0, dz - 1].contains(k)) {
                for i in (0..dx).rev().filter(|i| [0, dx - 1].contains(i)) {
                    let x = left + (i + k) * 16;
                    let y = top + (k - i) * 8 + layer * 50;
                    posts.push(Post {
                        at: [x as f32 + 7.5, y as f32 - 10.0],
                        in_front: k == dz - 1 && i == 0,
                    });
                }
            }
        }
        posts
    }
}

/// The word over a page whose block does nothing special when the config turns warding off.
pub mod stamp {
    use super::Kind;

    pub const TEXT: &str = "NERFED";
    pub const COLOR: u32 = 0xFFFF_5050;
    /// The corner it is turned about and starts from.
    pub const AT: [i32; 2] = [30, 80];
    /// Clockwise.
    pub const DEGREES: f32 = 45.0;
    pub const SCALE: f32 = 2.0;

    /// `warding` is the option `allow_warded_stone`. The original asks the same of the arcane door, but only on an
    /// arcane page, and the door's is an infusion one: it is never stamped.
    pub fn is_on(kind: Kind, key: &str, warding: bool) -> bool {
        let warded = ["WARDEDSTONE", "WARDEDGLASS", "ARCANEDOOR"].contains(&key);
        kind == Kind::Arcane && warded && !warding
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aspects::aspect::Aspect;
    use crate::recipes::book::TYPES;
    use crate::research::book::{Page, structures};
    use crate::thaumonomicon_pages::pages;
    use std::path::{Path, PathBuf};

    fn read(dir: &Path, found: &mut Vec<(String, Value)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                read(&path, found);
                continue;
            }
            let json: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            if TYPES.iter().any(|kind| json["type"] == *kind) {
                found.push((path.display().to_string(), json));
            }
        }
    }

    /// The recipes the mod ships.
    fn shipped() -> RecipeBook {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/data/thaumrust_3/recipe");
        let mut files = Vec::new();
        read(&dir, &mut files);
        let (book, refused) = RecipeBook::load(files.iter().map(|(id, json)| (id.as_str(), json)));
        assert_eq!(refused, []);
        book
    }

    /// The count at `seconds` on a page that was opened at 0.
    fn after(seconds: u64) -> Cycle {
        let mut cycle = Cycle::default();
        for second in 0..=seconds {
            cycle.advance(second * 1_001);
        }
        cycle
    }

    fn output(book: &RecipeBook, kind: Kind, key: &str, seconds: u64) -> String {
        let shown = Shown::find(book, kind, key, after(seconds)).expect(key);
        shown.recipe.output().item_id.clone()
    }

    #[test]
    fn every_alternative_of_every_page_is_the_recipe_its_id_names() {
        let book = shipped();
        let mut count = 0;
        for (kind, key) in pages().values().flatten().filter_map(Page::recipe) {
            if !matches!(kind, Kind::Arcane | Kind::Infusion) {
                assert!(Shown::find(&book, kind, key, after(0)).is_none());
                continue;
            }
            let ids = recipe_ids(kind, key).unwrap();
            for index in 0..ids.len() {
                let recipe = alternative(&book, key, ids, index).expect(key);
                let is_arcane = matches!(recipe, GridRecipe::Arcane(_));
                assert_eq!(is_arcane, kind == Kind::Arcane, "{key} {index}");
            }
            assert!(Shown::find(&book, kind, key, after(0)).is_some());
            count += 1;
        }
        assert!(count > 50, "{count}");
    }

    #[test]
    fn a_list_shows_the_next_recipe_each_second_and_starts_again() {
        let book = shipped();
        let clusters =
            [0, 1, 4, 5, 6].map(|at| output(&book, Kind::Infusion, "C_CRYSTALCLUSTER", at));
        let expected = ["air", "fire", "vis", "mixed", "air"];
        assert_eq!(
            clusters,
            expected.map(|name| format!("thaumrust_3:{name}_crystal_cluster"))
        );
        // Four recipes, not five.
        assert_eq!(
            output(&book, Kind::Infusion, "C_GOLEMTALLOW", 4),
            output(&book, Kind::Infusion, "C_GOLEMTALLOW", 0)
        );
        // Warded stone turns with its dye.
        for (at, colour) in [(0, "black"), (1, "red"), (15, "white"), (16, "black")] {
            let shown = Shown::find(&book, Kind::Arcane, "WARDEDSTONE", after(at)).unwrap();
            assert_eq!(
                shown.recipe.output().item_id,
                format!("thaumrust_3:{colour}_warded_stone")
            );
            let dye = shown.ingredients()[7];
            assert_eq!(dye.0, [48, 140]);
            assert_eq!(dye.1.item, format!("minecraft:{colour}_dye"));
        }
    }

    #[test]
    fn a_key_of_two_kinds_is_the_pages_own() {
        let book = shipped();
        let candle = Shown::find(&book, Kind::Arcane, "TALLOW", after(0)).unwrap();
        assert!(candle.recipe.output().item_id.ends_with("tallow_candle"));
        assert!(Shown::find(&book, Kind::Infusion, "TALLOW", after(0)).is_none());
        assert!(Shown::find(&book, Kind::Arcane, "NOPE", after(0)).is_none());
        let empty = RecipeBook::default();
        assert!(Shown::find(&empty, Kind::Arcane, "TALLOW", after(0)).is_none());
    }

    fn book_of(mut json: Value) -> RecipeBook {
        if json["type"] == TYPES[1] {
            json["aspects"] = serde_json::json!({ "magic": 1 });
        }
        let (book, refused) = RecipeBook::load([("t:a", &json)]);
        assert_eq!(refused, []);
        book
    }

    fn places(kind: Kind, key: &str, recipe: Value) -> Vec<[i32; 2]> {
        let book = book_of(recipe);
        let shown = Shown::find(&book, kind, key, after(0)).unwrap();
        shown.ingredients().into_iter().map(|(at, _)| at).collect()
    }

    #[test]
    fn a_pattern_stands_from_the_top_left_and_skips_empty_cells() {
        let recipe = |kind: &str, key: &str| {
            serde_json::json!({
                "type": kind, "order": 1, "recipe_key": key, "vis": 1,
                "pattern": ["A ", " A", "A "], "key": { "A": "minecraft:stone" },
                "result": { "id": "minecraft:dirt" }
            })
        };
        assert_eq!(
            places(Kind::Arcane, "JAR", recipe(TYPES[0], "JAR")),
            [[16, 76], [48, 108], [16, 140]]
        );
        assert_eq!(
            places(Kind::Infusion, "MIRROR", recipe(TYPES[1], "MIRROR")),
            [[16, 68], [48, 100], [16, 132]]
        );
    }

    #[test]
    fn a_recipe_without_a_pattern_fills_rows_of_three() {
        let recipe = |kind: &str, key: &str| {
            serde_json::json!({
                "type": kind, "order": 1, "recipe_key": key, "vis": 1,
                "ingredients": ["minecraft:a", "minecraft:b", "minecraft:c", "minecraft:d"],
                "result": { "id": "minecraft:dirt" }
            })
        };
        let expected = [[16, 68], [48, 68], [80, 68], [16, 100]];
        // The same height on both pages, though an arcane pattern stands lower.
        assert_eq!(
            places(Kind::Arcane, "JAR", recipe(TYPES[0], "JAR")),
            expected
        );
        assert_eq!(
            places(Kind::Infusion, "MIRROR", recipe(TYPES[1], "MIRROR")),
            expected
        );
    }

    #[test]
    fn a_page_says_the_cost_and_an_infusion_its_aspects() {
        let book = shipped();
        let stone = Shown::find(&book, Kind::Arcane, "WARDEDSTONE", after(0)).unwrap();
        assert_eq!(stone.cost_line(), "10 vis");
        assert!(stone.aspects().is_none());
        let cluster = Shown::find(&book, Kind::Infusion, "C_CRYSTALCLUSTER", after(0)).unwrap();
        assert_eq!(cluster.cost_line(), "100 vis");
        let aspects = cluster.aspects().unwrap().sorted_by_name();
        let amount = |aspect| aspects.iter().find(|(a, _)| *a == aspect).map(|(_, n)| *n);
        assert_eq!(aspects.len(), 3);
        assert_eq!(amount(Aspect::Crystal), Some(8));
    }

    #[test]
    fn aspects_stand_in_one_row() {
        let at = |count| aspects_at(count).collect::<Vec<_>>();
        assert!(at(0).is_empty());
        assert_eq!(at(1), [[44, 167]]);
        assert_eq!(at(3), [[28, 167], [46, 167], [64, 167]]);
        assert_eq!((at(5)[0], at(5)[4]), ([12, 167], [84, 167]));
        assert_eq!(at(6)[0], [4, 167]);
    }

    fn shipped_file(id: &str) -> Value {
        let path = id.strip_prefix("thaumrust_3:").expect(id);
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("content/data/thaumrust_3/recipe");
        let file = std::fs::read(dir.join(format!("{path}.json"))).expect(id);
        serde_json::from_slice(&file).unwrap()
    }

    #[test]
    fn every_crafting_page_reads_its_recipes() {
        let mut count = 0;
        for (kind, key) in pages().values().flatten().filter_map(Page::recipe) {
            if kind != Kind::Crafting {
                continue;
            }
            for id in recipe_ids(kind, key).expect(key) {
                let page = Workbench::read(&shipped_file(id)).expect(id);
                assert!((1..=9).contains(&page.cells.len()), "{id}");
                count += 1;
            }
        }
        // Sixteen markers and the others.
        assert!(count >= 30, "{count}");
    }

    #[test]
    fn a_workbench_pattern_keeps_its_gaps() {
        let axe = shipped_file("thaumrust_3:crafting/thaumium_axe");
        let axe = Workbench::read(&axe).unwrap();
        assert_eq!(axe.title, "Workbench");
        assert_eq!(axe.cells[..2], [[16, 76], [48, 76]]);
        let gaps = serde_json::json!({ "pattern": ["A A", " B "] });
        let gaps = Workbench::read(&gaps).unwrap();
        assert_eq!(gaps.cells, [[16, 76], [80, 76], [48, 108]]);
    }

    #[test]
    fn a_shapeless_workbench_fills_rows_of_three_and_says_so() {
        let recipe = serde_json::json!({ "ingredients": ["a", "b", "c", "d"] });
        let page = Workbench::read(&recipe).unwrap();
        assert_eq!(page.title, "Workbench (Shapeless)");
        assert_eq!(page.cells, [[16, 76], [48, 76], [80, 76], [16, 108]]);
        let special = serde_json::json!({ "type": "minecraft:crafting_special_repairitem" });
        assert_eq!(Workbench::read(&special), None);
    }

    #[test]
    fn markers_take_turns_and_a_removed_one_has_none() {
        let ids = recipe_ids(Kind::Crafting, "MARKERBLOCK").unwrap();
        let place = |id: &str| ids.iter().position(|other| *other == id);
        let shown = |at| Workbench::find("MARKERBLOCK", after(at), place);
        assert_eq!([0, 1, 15, 16].map(shown), [0, 1, 15, 0].map(Some));
        let without_second = |id: &str| place(id).filter(|index| *index != 1);
        let shown = |at| Workbench::find("MARKERBLOCK", after(at), without_second);
        assert_eq!([0, 1, 14, 15].map(shown), [0, 2, 15, 0].map(Some));
        let none = |_: &str| None::<usize>;
        assert_eq!(Workbench::find("MARKERBLOCK", after(0), none), None);
        assert_eq!(Workbench::find("NOPE", after(0), place), None);
    }

    #[test]
    fn the_ground_and_the_cost_move_with_the_size() {
        let ground = |key: &str| structure::ground(&structures()[key]).at;
        assert_eq!(ground("THAUMONOMICON"), [-8, 71]);
        assert_eq!(ground("RESTABLE"), [-8, 75]);
        assert_eq!(ground("INFBENCH"), [-8, 46]);
        assert_eq!(ground("INFERNALFURNACE"), [-8, 96]);
        let (sign, line, at) = structure::cost(&structures()["INFERNALFURNACE"]).unwrap();
        assert_eq!(
            (sign.at, line.as_str(), at),
            ([-5, 168], "100 vis", [5, 183])
        );
        assert_eq!(structure::cost(&structures()["ACTABLE"]), None);
    }

    #[test]
    fn posts_join_the_corners_of_the_layers() {
        // One column: one post, from the wand down to the bookshelf.
        let column = &structures()["THAUMONOMICON"];
        let wand = column.placed()[0];
        let post = structure::Post {
            at: [wand.x as f32 + 7.5, wand.y as f32 - 10.0],
            in_front: true,
        };
        assert_eq!(structure::posts(column), [post]);
        // One layer has none.
        assert_eq!(structure::posts(&structures()["INFBENCH"]), []);

        let furnace = &structures()["INFERNALFURNACE"];
        let posts = structure::posts(furnace);
        assert_eq!(posts.len(), 8);
        let front: Vec<_> = posts.iter().filter(|post| post.in_front).collect();
        assert_eq!(front.len(), 2);
        let top_layer = furnace
            .placed()
            .into_iter()
            .filter(|block| block.layer == 0);
        let nearest = top_layer.max_by_key(|block| block.y).unwrap();
        assert_eq!(
            front[0].at,
            [nearest.x as f32 + 7.5, nearest.y as f32 - 10.0]
        );

        // A corner without a block has its post too.
        assert_eq!(structure::posts(&structures()["NODEMAGNET"]).len(), 8);
        assert_eq!(structure::posts(&structures()["RESTABLE"]).len(), 2);
    }

    #[test]
    fn lava_is_in_the_middle_of_the_furnace() {
        let mut placed = structures()["INFERNALFURNACE"].placed();
        placed.retain(|block| block.block == structure::LAVA);
        assert_eq!(placed.len(), 1);
        assert_eq!([placed[0].x, placed[0].y], [48, 91]);
    }

    #[test]
    fn warded_pages_are_stamped_only_without_warding() {
        for key in ["WARDEDSTONE", "WARDEDGLASS"] {
            assert!(stamp::is_on(Kind::Arcane, key, false));
            assert!(!stamp::is_on(Kind::Arcane, key, true));
        }
        assert!(!stamp::is_on(Kind::Arcane, "JAR", false));
        assert!(!stamp::is_on(Kind::Infusion, "ARCANEDOOR", false));
    }
}
