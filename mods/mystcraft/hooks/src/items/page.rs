use super::linking::PAGES;
use super::notebook;
use mod_api::*;
use rekkit_hooks::{Game, Stack, bridge};
use std::collections::HashMap;

pub const KEY: &str = "mystcraft_symbol";
pub const PLURAL: &str = "mystcraft_symbols";
pub const ID: &str = "mystcraft:page";
const BLANK: &str = "item.mystcraft.blank_page";

fn symbol(stack: &ItemStack) -> Option<String> {
    bridge::custom_data(stack)
        .remove(KEY)
        .filter(|id| !id.is_empty())
}

pub fn title(stack: &ItemStack) -> Text {
    match symbol(stack) {
        Some(id) => Text::translate(format!("symbol.mystcraft.{id}"), Vec::new()),
        None => Text::translate(BLANK, Vec::new()),
    }
}

pub fn tooltip(event: &mut ItemTooltipEvent<'_>) {
    let Some(id) = symbol(event.stack) else {
        return;
    };
    event.lines.push((
        Text::translate(format!("symbol.mystcraft.{id}"), Vec::new()),
        0xFFAA_AAAA,
    ));
}

fn symbol_list(stack: &ItemStack) -> Option<Vec<String>> {
    let patch = stack.components().map(|c| c.as_nbt())?;
    let Tag::Compound(data) = patch.get(&"minecraft:custom_data".into())? else {
        return None;
    };
    let Tag::List(items) = data.get(&PLURAL.into())? else {
        return None;
    };
    Some(
        items
            .iter()
            .filter_map(|tag| match tag {
                Tag::String(s) => Some(String::from_utf16_lossy(&s.0)),
                _ => None,
            })
            .collect(),
    )
}

pub struct Page;

#[mod_api::horizon_part]
impl ItemPart for Page {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        *event.name = Some(title(event.stack));
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(holder) = host.acting_player().map(|p| p.uuid()) else {
            return;
        };
        let Ok(slot) = usize::try_from(event.slot) else {
            return;
        };
        let Some(mut game) = Game::new(host).map(|game| game.with_player(holder, None)) else {
            return;
        };
        if game.item_id(event.stack.item()) != ID {
            return;
        }
        if let Some(symbols) = symbol_list(event.stack) {
            let whole = game.stack(event.stack);
            let pages: Vec<String> = (0..whole.count)
                .flat_map(|_| symbols.iter().cloned())
                .collect();
            let Ok(json) = ::serde_json::to_string(&pages) else {
                return;
            };
            let Some(mut book) = game.engine(&Stack {
                item: notebook::ID.to_owned(),
                count: 1,
                damage: 0,
                extra: None,
            }) else {
                return;
            };
            bridge::set_custom_data(&mut book, &HashMap::from([(PAGES.to_owned(), json)]), None);
            let held = game.stack(&book);
            game.set_slot(slot, Some(&held));
            return;
        }
        if bridge::custom_data(event.stack).contains_key(KEY) {
            return;
        }
        let mut stack = event.stack.clone();
        bridge::set_custom_data(
            &mut stack,
            &HashMap::from([(KEY.to_owned(), String::new())]),
            None,
        );
        let held = game.stack(&stack);
        game.set_slot(slot, Some(&held));
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    r.item_part(item, Page);
}
