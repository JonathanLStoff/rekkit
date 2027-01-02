use super::tool_kind;
use crate::tool_data;
use ex::materials;
use ex::modifiers;
use ex::tools::find;
use mod_api::*;
use rekkit_hooks::bridge;

const COLOUR: u32 = u32::MAX;

pub fn item_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if crate::tables::id_of(event.stack.item()) == Some(modifiers::CREATIVE) {
        if let Some(target) = bridge::custom_data(event.stack)
            .get(modifiers::TARGET_KEY)
            .filter(|target| !target.is_empty())
        {
            let line = format!("Target Lock: {}", target.replace('_', " "));
            event.lines.push((Text::literal(&line), COLOUR));
        }
        return;
    }
    let Some(kind) = tool_kind(host, event.stack) else {
        return;
    };
    if find(&kind).is_none() {
        return;
    }
    let tool = tool_data::of(event.stack, &kind);
    let made_of = tool
        .materials
        .iter()
        .filter_map(|id| materials::find(id))
        .map(|material| material.name)
        .collect::<Vec<_>>()
        .join(", ");
    let total = tool.durability();
    let left = if tool.broken {
        "Broken".to_owned()
    } else {
        format!(
            "Durability: {}/{}",
            total.saturating_sub(tool.damage),
            total
        )
    };
    let mut lines = vec![format!("Materials: {made_of}"), left];
    if tool.free_modifiers > 0 {
        lines.push(format!("Free modifiers: {}", tool.free_modifiers));
    }
    for line in lines {
        event.lines.push((Text::literal(&line), COLOUR));
    }
}

pub fn item_name(host: &dyn Host, event: &mut ItemNameEvent<'_>) {
    let Some(kind) = tool_kind(host, event.stack) else {
        return;
    };
    let tool = tool_data::of(event.stack, &kind);
    let name = tool.name.unwrap_or_else(|| kind.replace('_', " "));
    *event.name = Some(Text::literal(&name));
}
