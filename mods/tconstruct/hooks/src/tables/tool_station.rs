use super::{Ctx, NAME_KEY, Plan, Table, id_of, stack_of};
use crate::ranged::ammo;
use crate::tool_data;
use ex::crafting::{self, MATERIAL_KEY};
use ex::materials;
use ex::modifiers;
use ex::ranged::{self, Ammo};
use ex::tools::{self, TOOLS, Tool};
use mod_api::{ItemStack, Tag};
use rekkit_hooks::{bridge, machine};

pub const STATION_BLOCK: &str = "tconstruct:tool_station";
pub const FORGE_BLOCK: &str = "tconstruct:tool_forge";
const RESULT: usize = 0;
const BASE: usize = 1;
const FIRST_PART: usize = 2;
const STATION_PARTS: usize = 3;
const FORGE_PARTS: usize = 4;
const NS: &str = "tconstruct:";

pub const STATION: Table = Table {
    block: STATION_BLOCK,
    slots: 2 + STATION_PARTS,
    results: &[RESULT],
    inputs: &[BASE, 2, 3, 4],
    size: [176.0, 166.0],
    inventory: [8.0, 84.0],
    layout: station_layout,
    accepts: station_accepts,
    plan: station_plan,
};

pub const FORGE: Table = Table {
    block: FORGE_BLOCK,
    slots: 2 + FORGE_PARTS,
    results: &[RESULT],
    inputs: &[BASE, 2, 3, 4, 5],
    size: [176.0, 166.0],
    inventory: [8.0, 84.0],
    layout: forge_layout,
    accepts: forge_accepts,
    plan: forge_plan,
};

fn station_layout() -> Vec<Option<[f32; 2]>> {
    vec![
        Some([124.0, 34.0]),
        Some([24.0, 34.0]),
        Some([60.0, 16.0]),
        Some([60.0, 52.0]),
        Some([96.0, 34.0]),
    ]
}

fn forge_layout() -> Vec<Option<[f32; 2]>> {
    let mut slots = station_layout();
    slots.push(Some([96.0, 70.0]));
    slots
}

fn station_accepts(slot: usize, id: &str, _: &[String]) -> bool {
    accepts(slot, id, STATION_PARTS)
}

fn forge_accepts(slot: usize, id: &str, _: &[String]) -> bool {
    accepts(slot, id, FORGE_PARTS)
}

fn accepts(slot: usize, id: &str, parts_count: usize) -> bool {
    if slot == BASE {
        return id
            .strip_prefix(NS)
            .is_some_and(|rest| tools::find(rest).is_some() || modifiers::GEAR.contains(&rest));
    }
    (FIRST_PART..FIRST_PART + parts_count).contains(&slot)
        && (crafting::part_of_item(id).is_some() || modifiers::known(id))
}

fn station_plan(items: &[Option<ItemStack>], slot: usize, ctx: &Ctx<'_>) -> Option<Plan> {
    if slot != RESULT {
        return None;
    }
    build_plan(items, STATION_PARTS, false, ctx)
}

fn forge_plan(items: &[Option<ItemStack>], slot: usize, ctx: &Ctx<'_>) -> Option<Plan> {
    if slot != RESULT {
        return None;
    }
    build_plan(items, FORGE_PARTS, true, ctx)
}

fn build_plan(
    items: &[Option<ItemStack>],
    parts_count: usize,
    forge: bool,
    ctx: &Ctx<'_>,
) -> Option<Plan> {
    let filled: Vec<(usize, &ItemStack)> = (FIRST_PART..FIRST_PART + parts_count)
        .filter_map(|slot| items.get(slot)?.as_ref().map(|stack| (slot, stack)))
        .collect();
    if filled.is_empty() {
        return None;
    }
    let plan = match items.get(BASE)?.as_ref() {
        Some(base) if filled.iter().all(|(_, stack)| is_modifier(stack)) => modify(base, &filled),
        Some(base) => repair(base, &filled),
        None => assemble(&filled, forge),
    }?;
    Some(Plan {
        result: named(plan.result, ctx.nbt),
        inputs: plan.inputs,
    })
}

fn named(mut result: ItemStack, nbt: &mod_api::Compound) -> ItemStack {
    let Some(name) = machine::get::<String>(nbt, NAME_KEY).filter(|name| !name.is_empty()) else {
        return result;
    };
    let Some(mut tool) = tool_data::read(&result) else {
        return result;
    };
    if crafting::rename(&mut tool, &name) {
        tool_data::write(&mut result, &tool);
    }
    result
}

fn is_modifier(stack: &ItemStack) -> bool {
    id_of(stack.item()).is_some_and(modifiers::known)
}

fn key_of(stack: &ItemStack) -> Option<String> {
    let id = id_of(stack.item())?;
    if id != modifiers::POTION {
        return Some(id.to_owned());
    }
    Some(match potion_of(stack) {
        Some(potion) => format!("{id}#{potion}"),
        None => id.to_owned(),
    })
}

fn potion_of(stack: &ItemStack) -> Option<String> {
    let patch = stack.components().map(|c| c.as_nbt())?;
    let Some(Tag::Compound(contents)) = patch.get(&"minecraft:potion_contents".into()) else {
        return None;
    };
    if contents.get(&"custom_effects".into()).is_some()
        || contents.get(&"custom_color".into()).is_some()
    {
        return None;
    }
    match contents.get(&"potion".into()) {
        Some(Tag::String(id)) => Some(String::from_utf16_lossy(&id.0)),
        _ => None,
    }
}

fn material_of(stack: &ItemStack) -> Option<(&'static str, String)> {
    let part = crafting::part_of_item(id_of(stack.item())?)?;
    let material = bridge::custom_data(stack).get(MATERIAL_KEY)?.clone();
    Some((part.id, material))
}

fn modify(base: &ItemStack, filled: &[(usize, &ItemStack)]) -> Option<Plan> {
    let mut tool = tool_data::read(base)?;
    let keys: Vec<(String, u32)> = filled
        .iter()
        .filter_map(|(_, stack)| Some((key_of(stack)?, stack.count())))
        .collect();
    let set: Vec<(&str, u32)> = keys
        .iter()
        .map(|(key, count)| (key.as_str(), *count))
        .collect();
    if set.len() == filled.len() && modifiers::apply_set(&mut tool, &set) {
        let mut result = base.clone();
        tool_data::write(&mut result, &tool);
        let mut inputs = vec![(BASE, None)];
        inputs.extend(
            filled
                .iter()
                .map(|(slot, stack)| (*slot, (*stack).clone().shrink(stack.count()))),
        );
        return Some(Plan { result, inputs });
    }
    let mut inputs = vec![(BASE, None)];
    for (slot, stack) in filled {
        let id = id_of(stack.item())?;
        let used = if id == modifiers::CREATIVE {
            let target = bridge::custom_data(stack)
                .get(modifiers::TARGET_KEY)
                .cloned()
                .unwrap_or_default();
            modifiers::apply_creative(&mut tool, &target, stack.count())
        } else {
            modifiers::apply(&mut tool, &key_of(stack)?, stack.count())
        };
        if used == 0 {
            return None;
        }
        inputs.push((*slot, (*stack).clone().shrink(used)));
    }
    let mut result = base.clone();
    tool_data::write(&mut result, &tool);
    Some(Plan { result, inputs })
}

fn repair(base: &ItemStack, filled: &[(usize, &ItemStack)]) -> Option<Plan> {
    let [(slot, part)] = filled else {
        return None;
    };
    let mut tool = tool_data::read(base)?;
    let head = tools::find(&tool.kind)?.parts.first().copied()?;
    let (role, material) = material_of(part)?;
    if role != head || tool.materials.first() != Some(&material) {
        return None;
    }
    let value = materials::value_of(&material)?;
    if !crafting::repair(&mut tool, 1, value) {
        return None;
    }
    let mut result = base.clone();
    tool_data::write(&mut result, &tool);
    Some(Plan {
        result,
        inputs: vec![(BASE, None), (*slot, (*part).clone().shrink(1))],
    })
}

fn assemble(filled: &[(usize, &ItemStack)], forge: bool) -> Option<Plan> {
    let mut roles = Vec::with_capacity(filled.len());
    let mut materials = Vec::with_capacity(filled.len());
    for (index, (slot, stack)) in filled.iter().enumerate() {
        if *slot != FIRST_PART + index {
            return None;
        }
        let (role, material) = material_of(stack)?;
        roles.push(role);
        materials.push(material);
    }
    if let Some(ammo) = ranged::ammo_recipe(&roles) {
        return ammo_plan(filled, ammo, &materials);
    }
    let refs: Vec<&str> = materials.iter().map(String::as_str).collect();
    let (id, tool) = match TOOLS.iter().find(|kind| kind.parts.iter().eq(roles.iter())) {
        Some(kind) => {
            if !forge && kind.parts.len() > 3 {
                return None;
            }
            (kind.id, ex::tools::build::build(kind.id, &refs)?)
        }
        None => {
            let kind = ranged::KINDS
                .iter()
                .find(|kind| kind.parts.iter().eq(roles.iter()))?;
            (kind.id, ranged_tool(kind.id, &refs)?)
        }
    };
    let mut result = stack_of(&format!("{NS}{id}"), 1)?;
    tool_data::write(&mut result, &tool);
    Some(Plan {
        result,
        inputs: filled
            .iter()
            .map(|(slot, stack)| (*slot, (*stack).clone().shrink(1)))
            .collect(),
    })
}

fn ammo_plan(filled: &[(usize, &ItemStack)], ammo: Ammo, materials: &[String]) -> Option<Plan> {
    let head = materials::find(materials.first()?.as_str())?;
    let mut result = stack_of(ammo::item_id(ammo), ranged::ammo_per_craft(ammo))?;
    ammo::set_durability(&mut result, head.durability);
    Some(Plan {
        result,
        inputs: filled
            .iter()
            .map(|(slot, stack)| (*slot, (*stack).clone().shrink(1)))
            .collect(),
    })
}

fn ranged_tool(kind: &str, materials: &[&str]) -> Option<Tool> {
    for material in materials {
        materials::find(material)?;
    }
    Some(Tool {
        kind: kind.to_owned(),
        materials: materials
            .iter()
            .map(|material| material.to_string())
            .collect(),
        modifiers: Vec::new(),
        luck_level: 0,
        free_modifiers: 0,
        damage: 0,
        broken: false,
        repairs: 0,
        name: None,
    })
}
