//! What the client shows of things: the item and number on a storage monitor, and the lines under an item's name.

use super::devices::read;
use super::stores::read_cell;
use super::{craft, id, item_of, name_of};
use ae::item::{Item, add};
use mod_api::*;
use rekkit_hooks::bridge;
use rekkit_hooks::game::build;

const GREY: u32 = 0xFFAA_AAAA;
const TYPES: usize = 63;
/// A pixel of the item, and of the number, in blocks (`RenderStorageMonitor`).
const ITEM: f32 = 16.0 / 42.0;
const LETTER: f32 = 1.0 / 62.0;

/// What clients get of a block's settings: a monitor shows its item and number.
pub fn sent(entity: &ModBlockEntity) -> Option<Compound> {
    let device = read(&entity.nbt);
    if device.ghosts.is_empty() {
        return None;
    }
    let key = "device".into();
    let value = entity.nbt.get(&key)?.clone();
    let mut nbt = Compound::default();
    nbt.insert(key, value);
    Some(nbt)
}

fn built(host: &dyn ClientHost, item: &Item) -> Option<ItemStack> {
    let key = Identifier::parse(&item.id).ok()?;
    build(host.item_key(&key)?, &item_of(item, 1))
}

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let Some(state) = host.block_state_string(event.state) else {
        return;
    };
    if !state.starts_with(&id("storage_monitor")) || !state.contains("powered=true") {
        return;
    }
    let device = read(&event.entity.nbt);
    let shown = device.filter().into_iter().next();
    let Some(item) = shown.and_then(|item| built(host, &item)) else {
        return;
    };
    let front = state
        .split_once("facing=")
        .and_then(|(_, rest)| rest.split([',', ']']).next())
        .unwrap_or("south");
    let (axis, degrees) = match front {
        "east" => ([0.0, 1.0, 0.0], 90.0),
        "north" => ([0.0, 1.0, 0.0], 180.0),
        "west" => ([0.0, 1.0, 0.0], 270.0),
        "up" => ([1.0, 0.0, 0.0], -90.0),
        "down" => ([1.0, 0.0, 0.0], 90.0),
        _ => ([0.0, 1.0, 0.0], 0.0),
    };
    let count = device.shown;
    let text = match count {
        1_000_001.. => format!("{}M", count / 1_000_000),
        10_000.. => format!("{}K", count / 1000),
        _ => count.to_string(),
    };
    let draw = &mut *event.draw;
    draw.push();
    draw.rotate_about(axis, degrees, [0.5; 3]);
    draw.push();
    draw.translate([0.5, 0.6, 1.01]);
    draw.scale([ITEM, ITEM, 0.005]);
    draw.item(&item, ItemDisplayContext::Gui, None, 0);
    draw.pop();
    draw.translate([0.5, 0.36, 1.015]);
    draw.scale([LETTER, -LETTER, 1.0]);
    let text = Text::literal(text);
    let width = draw.text_width(&text).unwrap_or(0.0);
    let _ = draw.text(&text, [-width / 2.0, 0.0], 0xFF00_0000, false, None);
    draw.pop();
}

fn name(host: &dyn ClientHost, item: &Item) -> String {
    built(host, item).map_or_else(|| item.id.clone(), |stack| host.hover_name(&stack))
}

/// `addInformation` of the mod's items.
pub fn lines(host: &dyn ClientHost, held: &ItemStack) -> Vec<String> {
    let item = held.item().id(host);
    let mut lines = Vec::new();
    let Some(own) = name_of(&item) else {
        return lines;
    };
    if let Some(cell) = read_cell(&item, held) {
        if !cell.name.is_empty() {
            lines.push(cell.name.clone());
        }
        lines.push(format!("{} of {} Bytes Used", cell.used(), cell.bytes));
        lines.push(format!("{} of {TYPES} Types", cell.stacks.len()));
        if !cell.filter.is_empty() {
            lines.push("Preformatted".into());
        }
    } else if own == "wireless_access_terminal" {
        let linked = bridge::custom_data(held).contains_key("key");
        lines.push(if linked { "Linked" } else { "Unlinked" }.into());
    } else if own == craft::ENCODED
        && let Some(pattern) = craft::decode(&bridge::custom_data(held))
    {
        let output = &pattern.output;
        lines.push(format!(
            "Crafts: {} {}",
            output.count,
            name(host, &output.item)
        ));
        let mut parts = Vec::new();
        for part in pattern.grid.iter().flatten() {
            add(&mut parts, &part.many(1));
        }
        for (i, part) in parts.iter().enumerate() {
            let word = if i == 0 { "With" } else { "and" };
            lines.push(format!("{word} {} {}", part.count, name(host, &part.item)));
        }
    }
    lines
}

pub fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    for line in lines(host, event.stack) {
        event.lines.push((Text::literal(&line), GREY));
    }
}
