use super::{Ctx, Plan, Table, id_of, stack_of};
use ex::crafting::{self, MATERIAL_KEY};
use ex::materials;
use mod_api::ItemStack;
use rekkit_hooks::bridge;
use std::collections::HashMap;

const BLOCK: &str = "tconstruct:part_builder";
pub const SHARD: &str = "tconstruct:tool_shard";

struct Half {
    pattern: usize,
    material: usize,
    part: usize,
    shard: usize,
}

const HALVES: [Half; 2] = [
    Half {
        pattern: 0,
        material: 2,
        part: 4,
        shard: 5,
    },
    Half {
        pattern: 1,
        material: 3,
        part: 6,
        shard: 7,
    },
];

pub const TABLE: Table = Table {
    block: BLOCK,
    slots: 8,
    results: &[4, 6],
    inputs: &[0, 1, 2, 3],
    size: [176.0, 166.0],
    inventory: [8.0, 84.0],
    layout,
    accepts,
    plan,
};

fn layout() -> Vec<Option<[f32; 2]>> {
    vec![
        Some([40.0, 27.0]),
        Some([40.0, 45.0]),
        Some([58.0, 27.0]),
        Some([58.0, 45.0]),
        Some([102.0, 27.0]),
        Some([120.0, 27.0]),
        Some([102.0, 45.0]),
        Some([120.0, 45.0]),
    ]
}

fn accepts(slot: usize, id: &str, tags: &[String]) -> bool {
    match slot {
        0 | 1 => crafting::part_of_pattern(id).is_some(),
        2 | 3 => {
            let refs: Vec<&str> = tags.iter().map(String::as_str).collect();
            materials::from_item(id, &refs).is_some()
        }
        _ => false,
    }
}

fn tagged(kind: &str) -> HashMap<String, String> {
    HashMap::from([(MATERIAL_KEY.to_owned(), kind.to_owned())])
}

fn plan(items: &[Option<ItemStack>], slot: usize, ctx: &Ctx<'_>) -> Option<Plan> {
    let half = HALVES.iter().find(|half| half.part == slot)?;
    if items.get(half.shard)?.is_some() {
        return None;
    }
    let pattern = items.get(half.pattern)?.as_ref()?;
    let material = items.get(half.material)?.as_ref()?;
    let part = crafting::part_of_pattern(id_of(pattern.item())?)?;
    let named = ctx.named.get(half.material)?.as_ref()?;
    let refs: Vec<&str> = named.tags.iter().map(String::as_str).collect();
    let (kind, value) = materials::from_item(&named.id, &refs)?;
    let need = crafting::items_needed(part, value);
    if material.count() < need {
        return None;
    }
    let mut result = stack_of(&format!("tconstruct:{}", part.id), 1)?;
    bridge::set_custom_data(&mut result, &tagged(kind), None);
    let mut inputs = vec![(half.material, material.clone().shrink(need))];
    let left = crafting::remainder(part, value);
    if left > 0 {
        let mut shard = stack_of(SHARD, left)?;
        bridge::set_custom_data(&mut shard, &tagged(kind), None);
        inputs.push((half.shard, Some(shard)));
    }
    Some(Plan { result, inputs })
}
