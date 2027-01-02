use crate::parts::{self, PartKind};
use crate::tools::Tool;

pub const BLANK_PATTERN: &str = "tconstruct:blank_pattern";
pub const MATERIAL_KEY: &str = "tconstruct_material";
pub const NAME_LIMIT: usize = 32;
const NS: &str = "tconstruct:";
const PATTERN_SUFFIX: &str = "_pattern";
const CAST_SUFFIX: &str = "_cast";

pub fn pattern_id(part: &PartKind) -> String {
    format!("{NS}{}{PATTERN_SUFFIX}", part.id)
}

pub fn part_of_item(item: &str) -> Option<&'static PartKind> {
    parts::find(item.strip_prefix(NS)?)
}

pub fn part_of_pattern(item: &str) -> Option<&'static PartKind> {
    let id = item.strip_prefix(NS)?.strip_suffix(PATTERN_SUFFIX)?;
    parts::find(id)
}

pub fn is_pattern(item: &str) -> bool {
    item == BLANK_PATTERN || part_of_pattern(item).is_some()
}

pub fn is_cast(item: &str) -> bool {
    item.strip_prefix(NS)
        .is_some_and(|rest| rest.ends_with(CAST_SUFFIX))
}

pub fn items_needed(part: &PartKind, value: u32) -> u32 {
    part.cost.div_ceil(value)
}

pub fn remainder(part: &PartKind, value: u32) -> u32 {
    items_needed(part, value) * value - part.cost
}

pub fn rename(tool: &mut Tool, name: &str) -> bool {
    let clean: String = name.chars().filter(|c| !c.is_control()).collect();
    if clean.chars().count() > NAME_LIMIT {
        return false;
    }
    tool.name = (!clean.is_empty()).then_some(clean);
    true
}

pub fn repair(tool: &mut Tool, items: u32, value: u32) -> bool {
    if tool.damage == 0 && !tool.broken {
        return false;
    }
    let mods = match tool.free_modifiers {
        0 => 0.7,
        1 => 0.8,
        2 => 0.9,
        _ => 1.0,
    };
    let count = ((100u32.saturating_sub(tool.repairs)) as f32 / 100.0).max(0.5);
    let base = tool.durability() as f32;
    let raw = ((50.0 * items as f32 + base * 0.4 * value as f32) * mods) as u32;
    let amount = (raw as f32 * count) as u32;
    tool.damage = tool.damage.saturating_sub(amount);
    tool.broken = false;
    tool.repairs = tool.repairs.saturating_add(items);
    true
}
