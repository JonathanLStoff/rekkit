//! Machine recipes: the JSON tables (one file per machine) and the lookups the machine and its hooks use.

use std::sync::LazyLock;

use rekkit_core::inventory::ItemStack;
use serde::Deserialize;

use crate::machine::{Kind, Recipe, SecondaryOutput};

/// Answers whether an item id is in a tag, both written "namespace:path" without '#'.
pub type HasTag<'a> = &'a dyn Fn(&str, &str) -> bool;
/// Answers an item id's largest stack.
pub type StackSize<'a> = &'a dyn Fn(&str) -> u32;

/// The original's energy for a vanilla smelting result (`FurnaceManager#loadRecipes`): 1600, halved for food.
const FURNACE_ENERGY: u64 = 1600;

#[derive(Deserialize)]
struct Row {
    energy: u64,
    inputs: Vec<RowInput>,
    output: RowStack,
    secondary: Option<RowSecondary>,
}

#[derive(Deserialize)]
struct RowInput {
    item: Option<String>,
    tag: Option<String>,
    count: u32,
}

#[derive(Deserialize)]
struct RowStack {
    item: String,
    count: u32,
}

#[derive(Deserialize)]
struct RowSecondary {
    item: String,
    count: u32,
    chance: u32,
}

struct Entry {
    energy: u64,
    inputs: Vec<RowInput>,
    output: RowStack,
    secondary: Option<RowSecondary>,
    bonus_copy: bool,
}

/// Exact-item rows first, then tag rows; file order within each group.
fn table(rows: &str, kind: Kind) -> Vec<Entry> {
    let rows: Vec<Row> = serde_json::from_str(rows).expect("thermal_rustpansion recipe JSON");
    let mut entries: Vec<Entry> = rows
        .into_iter()
        .map(|row| {
            let bonus_copy = kind == Kind::Sawmill
                && row
                    .secondary
                    .as_ref()
                    .is_some_and(|s| s.item == "thermal_rustpansion:sawdust");
            Entry {
                energy: row.energy,
                inputs: row.inputs,
                output: row.output,
                secondary: row.secondary,
                bonus_copy,
            }
        })
        .collect();
    entries.sort_by_key(|e| e.inputs.iter().any(|i| i.tag.is_some()));
    entries
}

static PULVERIZER: LazyLock<Vec<Entry>> =
    LazyLock::new(|| table(include_str!("recipes/pulverizer.json"), Kind::Pulverizer));
static SAWMILL: LazyLock<Vec<Entry>> =
    LazyLock::new(|| table(include_str!("recipes/sawmill.json"), Kind::Sawmill));
static SMELTER: LazyLock<Vec<Entry>> =
    LazyLock::new(|| table(include_str!("recipes/smelter.json"), Kind::Smelter));

fn entries(kind: Kind) -> &'static [Entry] {
    match kind {
        Kind::Furnace => &[],
        Kind::Pulverizer => &PULVERIZER,
        Kind::Sawmill => &SAWMILL,
        Kind::Smelter => &SMELTER,
    }
}

fn input_matches(want: &RowInput, slot: &ItemStack, has_tag: HasTag) -> bool {
    if slot.count < want.count {
        return false;
    }
    match (&want.item, &want.tag) {
        (Some(item), _) => slot.item_id == *item,
        (None, Some(tag)) => has_tag(&slot.item_id, tag),
        (None, None) => false,
    }
}

/// The slot each row input takes, in the row's order: the direct order first, then the swap for two inputs.
fn assign(
    inputs: &[RowInput],
    input_slots: &[usize],
    slots: &[Option<ItemStack>],
    has_tag: HasTag,
) -> Option<Vec<usize>> {
    let direct = input_slots.to_vec();
    let swapped: Vec<usize> = direct.iter().rev().copied().collect();
    [direct.clone(), swapped].into_iter().find(|order| {
        order.len() == inputs.len()
            && inputs.iter().zip(order).all(|(want, &slot)| {
                matches!(slots.get(slot), Some(Some(have)) if input_matches(want, have, has_tag))
            })
    })
}

/// The recipe for what lies in the machine's input slots (`slots` is the whole inventory; `kind.spec().input_slots`
/// says which are inputs), with each tag replaced by the item that is really there. None for the furnace, and when
/// nothing matches or a stack is too small.
pub fn find(
    kind: Kind,
    slots: &[Option<ItemStack>],
    has_tag: HasTag,
    stack_size: StackSize,
) -> Option<Recipe> {
    let input_slots = kind.spec().input_slots;
    entries(kind).iter().find_map(|entry| {
        if entry.inputs.len() != input_slots.len() {
            return None;
        }
        let order = assign(&entry.inputs, input_slots, slots, has_tag)?;
        let inputs = order
            .iter()
            .zip(&entry.inputs)
            .map(|(&slot, want)| {
                let mut stack = slots[slot].clone()?;
                stack.count = want.count;
                Some(stack)
            })
            .collect::<Option<Vec<ItemStack>>>()?;
        let stack = |id: &str, count: u32| ItemStack::new(id, count).with_max_stack(stack_size(id));
        Some(Recipe {
            inputs,
            energy: entry.energy,
            primary: stack(&entry.output.item, entry.output.count),
            secondary: entry.secondary.as_ref().map(|s| SecondaryOutput {
                stack: stack(&s.item, s.count),
                chance: s.chance,
            }),
            food: false,
            bonus_copy: entry.bonus_copy,
        })
    })
}

/// Whether any recipe of the machine takes this item (what a slot or a hopper may put in). Always false for the furnace.
pub fn is_input(kind: Kind, id: &str, has_tag: HasTag) -> bool {
    entries(kind).iter().any(|entry| {
        entry
            .inputs
            .iter()
            .any(|want| match (&want.item, &want.tag) {
                (Some(item), _) => item == id,
                (None, Some(tag)) => has_tag(id, tag),
                (None, None) => false,
            })
    })
}

/// The furnace's recipe from Minecraft's own smelting result: one input item, the given output.
pub fn smelting(input: &ItemStack, result: ItemStack, food: bool) -> Recipe {
    let mut one = input.clone();
    one.count = 1;
    // `FurnaceManager#loadRecipes`: food halves the energy; a dust making an ingot costs 10/16 of it.
    // Dust and ingot are told apart by the id text, since the hook gives no item classes.
    let mut energy = if food {
        FURNACE_ENERGY / 2
    } else {
        FURNACE_ENERGY
    };
    if input.item_id.contains("dust") && result.item_id.contains("ingot") {
        energy = energy * 10 / 16;
    }
    Recipe {
        inputs: vec![one],
        energy,
        primary: result,
        secondary: None,
        food,
        bonus_copy: false,
    }
}
