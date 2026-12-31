use mod_api::*;
use rekkit_hooks::bridge;

use crate::items::page::KEY;
use ex::client::textures::{PAGE_PARCHMENT, PAGE_PARCHMENT_PART, SYMBOL_SHEET, cell_part};

const ID: &str = "mystcraft:page";
const SIZE: [f32; 2] = [30.0, 40.0];
const INK: u32 = 0xFF3A_2A1A;
const CENTRES: [[f32; 2]; 4] = [[15.0, 6.0], [24.0, 20.0], [15.0, 33.0], [6.0, 20.0]];
const STEP: f32 = 5.0;

fn symbol_id(stack: &ItemStack) -> Option<String> {
    bridge::custom_data(stack)
        .remove(KEY)
        .filter(|id| !id.is_empty())
}

pub fn draw(draw: &mut dyn DrawContext, origin: [f32; 2], id: &str) {
    let Some(symbol) = ex::symbols::find(id) else {
        return;
    };
    draw.sprite(
        PAGE_PARCHMENT,
        PAGE_PARCHMENT_PART,
        [origin[0], origin[1], SIZE[0], SIZE[1]],
        None,
    );
    for (word, centre) in symbol.words.iter().zip(CENTRES) {
        let Some(cells) = ex::symbols::words::cells(word) else {
            continue;
        };
        for (n, cell) in cells.iter().enumerate() {
            let x = origin[0] + centre[0] + (n % 3) as f32 * STEP - STEP;
            let y = origin[1] + centre[1] + (n / 3) as f32 * STEP - STEP;
            draw.sprite(
                SYMBOL_SHEET,
                cell_part(*cell),
                [x, y, STEP, STEP],
                Some(INK),
            );
        }
    }
}

pub fn component(event: &mut TooltipComponentEvent<'_>) -> Option<[f32; 2]> {
    symbol_id(event.stack).map(|_| SIZE)
}

pub fn component_draw(event: &mut TooltipComponentDrawEvent<'_>) {
    let Some(id) = symbol_id(event.stack) else {
        return;
    };
    draw(event.draw, event.origin, &id);
}

pub struct PageArt;

#[mod_api::horizon_part]
impl ItemPart for PageArt {
    fn tooltip_component(
        &self,
        _: &dyn ClientHost,
        event: &mut TooltipComponentEvent<'_>,
    ) -> Option<[f32; 2]> {
        component(event)
    }

    fn tooltip_component_draw(
        &self,
        _: &dyn ClientHost,
        event: &mut TooltipComponentDrawEvent<'_>,
    ) {
        component_draw(event);
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(ID);
    r.item_part(key, PageArt);
}
