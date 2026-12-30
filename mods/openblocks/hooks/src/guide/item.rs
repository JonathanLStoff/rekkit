//! The guides' item (`ItemGuide`): what it keeps of the guide it was, and its tooltip.

use mod_api::*;
use ox::guide::block_entity::Guide;
use ox::guide::item::{Line, lines};

use super::block_entity::{BUILDER, GUIDE, number, write};

const CUSTOM_DATA: &str = "minecraft:custom_data";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    for name in [GUIDE, BUILDER] {
        let item = r.item_key(name);
        r.item_part(item, Words);
    }
}

/// What the stack keeps of a guide; none for one nobody placed yet.
pub fn kept(stack: &ItemStack) -> Option<Compound> {
    match stack.components()?.as_nbt().get(&CUSTOM_DATA.into()) {
        Some(Tag::Compound(data)) => Some(data.clone()),
        _ => None,
    }
}

pub fn keep(stack: &mut ItemStack, guide: &Guide) {
    let mut data = Compound::default();
    write(&mut data, guide);
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("a guide's item could not be written: {error:?}");
    }
}

struct Words;

#[mod_api::horizon_part]
impl ItemPart for Words {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        const GREY: u32 = 0xFFAA_AAAA;
        let Some(data) = kept(event.stack) else {
            return;
        };
        for line in lines(|name| number(&data, name)) {
            let line = match line {
                Line::Numbers(key, numbers) => {
                    let numbers = numbers.iter().map(|n| Text::literal(n.to_string()));
                    Text::translate(key, numbers.collect())
                }
                Line::Colour(key, digits) => Text::translate(key, vec![Text::literal(digits)]),
                Line::Shape(key, name) => Text::translate(key, vec![Text::translate(name, vec![])]),
            };
            event.lines.push((line, GREY));
        }
    }
}
