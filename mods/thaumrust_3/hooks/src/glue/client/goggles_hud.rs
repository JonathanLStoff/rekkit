//! The read-out of the Goggles of Revealing: a GUI layer with the nearest node the client knows.

use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use mod_api::*;
use tc::client::goggles_hud::{Readout, readout};

use crate::glue::aura_sync::with_known;

const LAYER: &str = "thaumrust_3:goggles";
const SHEET: &str = "thaumrust_3:gui/hud_particles";
const OPAQUE: u32 = 0xFF00_0000;
/// The original measures from the eyes, this much above the feet.
const EYES: f64 = 1.62;

static GOGGLES: OnceLock<ItemKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    GOGGLES.get_or_init(|| r.item_key("thaumrust_3:goggles_of_revealing"));
}

pub fn layers(event: &mut RegisterGuiLayersEvent<'_>) {
    event.layers.push(GuiLayer {
        id: LAYER.into(),
        placement: GuiLayerPlacement::AboveAll,
    });
}

pub fn draw_layer(host: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
    if event.layer != LAYER || host.current_screen().is_some() || !worn(host) {
        return;
    }
    let [_, height] = event.draw.size();
    if let Some(shown) = nearest(host, height) {
        paint(event.draw, &shown);
    }
}

/// Whether this client's player wears the goggles.
pub fn worn(host: &dyn ClientHost) -> bool {
    let head = host
        .local_player()
        .and_then(|player| host.living(player.entity()))
        .and_then(|living| living.equipment(host, EquipmentSlot::Head));
    head.is_some_and(|stack| GOGGLES.get() == Some(&stack.item()))
}

fn nearest(host: &dyn ClientHost, height: f32) -> Option<Readout> {
    let [x, y, z] = host.local_player()?.entity().position(host)?;
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as u64);
    with_known(host, |known, dimension| {
        let node = known.closest(dimension, [x, y + EYES, z])?;
        let before = known.previous(node.key)?;
        Some(readout(node, before, height, millis))
    })?
}

fn paint(draw: &mut dyn DrawContext, shown: &Readout) {
    for line in &shown.lines {
        draw.text(&line.text, line.at, OPAQUE | line.color, true);
    }
    for piece in &shown.pieces {
        let [u, v] = piece.from;
        let [x, y] = piece.at;
        let [w, h] = piece.size;
        draw.sprite(SHEET, [u, v, w, h], [x, y, w, h], None);
    }
}
