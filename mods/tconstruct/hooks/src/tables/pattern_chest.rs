use super::{Ctx, Plan, Table};
use ex::crafting;
use mod_api::ItemStack;

const BLOCK: &str = "tconstruct:pattern_chest";
const SLOTS: usize = 36;
const COLUMNS: usize = 9;

pub const TABLE: Table = Table {
    block: BLOCK,
    slots: SLOTS,
    results: &[],
    inputs: &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35,
    ],
    size: [176.0, 222.0],
    inventory: [8.0, 140.0],
    layout,
    accepts,
    plan,
};

fn layout() -> Vec<Option<[f32; 2]>> {
    (0..SLOTS)
        .map(|slot| {
            Some([
                8.0 + 18.0 * (slot % COLUMNS) as f32,
                18.0 + 18.0 * (slot / COLUMNS) as f32,
            ])
        })
        .collect()
}

fn accepts(_: usize, id: &str, _: &[String]) -> bool {
    crafting::is_pattern(id) || crafting::is_cast(id)
}

fn plan(_: &[Option<ItemStack>], _: usize, _: &Ctx<'_>) -> Option<Plan> {
    None
}
