//! The vis bar of the casting wand in hand: a GUI layer. The Wand of Equal Trade's layer is in
//! `items::world_wands`.

use mod_api::*;
use tc::client::wand_hud::{self as hud, Above, TEXT_SCALE};
use tc::items::wand_vis::CastingWand;

use crate::glue::items::casting_wand;

const LAYER: &str = "thaumrust_3:casting_wand";
const SHEET: &str = "thaumrust_3:gui/hud_particles";
const WHITE: u32 = 0xFFFF_FFFF;

pub fn layers(event: &mut RegisterGuiLayersEvent<'_>) {
    event.layers.push(GuiLayer {
        id: LAYER.into(),
        placement: GuiLayerPlacement::AboveAll,
    });
}

pub fn draw_layer(host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
    if event.layer == LAYER && host.current_screen().is_none() {
        draw_vis(host, event.draw);
    }
}

fn draw_vis(host: &dyn ClientHost, draw: &mut dyn DrawContext) -> Option<()> {
    let player = host.local_player()?;
    let entity = player.entity();
    let held = host
        .living(entity)?
        .equipment(host, EquipmentSlot::MainHand)?;
    let wand = CastingWand::from_id(&held.item().id(host))?;
    let vis = casting_wand::vis(&held)?;

    let above = Above::new(
        player.is_creative(host) == Some(true),
        entity.is_under_water(host) == Some(true),
    );
    let at = hud::place(draw.size(), above);
    for piece in hud::bar(at, hud::filled(vis, wand.max_vis())) {
        draw.sprite(SHEET, piece.from, piece.to, None);
    }

    let text = hud::vis_text(vis);
    let place = hud::vis_place(at, draw.text_width(&text));
    draw.text_scaled(&text, place, WHITE, true, TEXT_SCALE);
    // What is missing from a price of 100 is the discount in percent.
    let discount = 100 - casting_wand::cost(host, player, 100);
    if let Some(text) = hud::discount_text(discount) {
        let place = hud::discount_place(at, draw.text_width(&text));
        draw.text_scaled(&text, place, WHITE, true, TEXT_SCALE);
    }
    Some(())
}
