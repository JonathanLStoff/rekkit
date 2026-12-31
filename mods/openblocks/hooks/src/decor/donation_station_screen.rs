//! The donation station's slot and its screen: whose mod the item in the slot is from. The original
//! opens the author's address then; the port opens none, so the button is never enabled.

use mod_api::*;
use ox::decor::donation_station_screen::{
    AUTHORS, BUTTON, BUTTON_TEXT, INVENTORY, NAME, SIZE, SLOT, says,
};
use ox::redstone::bigbutton_screen::{panel, slot_frame};
use rekkit_hooks::page::LABEL;

use super::donation_station::STATION;
use crate::base::panel::Panel;

const MENU: &str = "openblocks:donation_station";
const SHEET: &str = "openblocks:gui/components";
/// Where the sheet has the box of a disabled button, from where it has the panel's.
const DISABLED: [f32; 2] = [40.0, 5.0];

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let block = r.block_key(STATION);
    // `IInventory` with no sides of its own: a hopper reaches the slot from anywhere.
    r.block_container(
        &block,
        ModContainer {
            slots: 1,
            menu: Some(MENU.into()),
            inputs: vec![0],
            outputs: vec![0],
            faces: std::array::from_fn(|_| vec![0]),
        },
    );
    r.block_entity_part_on_block(block, StationScreen);
}

struct StationScreen;

#[mod_api::horizon_part]
impl BlockPart for StationScreen {}

#[mod_api::horizon_part]
impl BlockEntityPart for StationScreen {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: vec![Some(SLOT)],
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let Some((_, authors)) = found(host) else {
            return;
        };
        let width = |text: &str| host.text_width(&Text::literal(text)).unwrap_or(0) as f32;
        let lines = AUTHORS.tooltip(&authors, event.at, width);
        event.lines.extend(lines.into_iter().flatten());
    }

    fn screen_draw_v2(&self, host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let origin = event.origin;
        let draw = &mut *event.draw;
        let panel = Panel {
            size: SIZE,
            title: "openblocks.gui.donationstation",
            frames: &[slot_frame(SLOT)],
            inventory: INVENTORY,
        };
        panel.draw(host, draw, origin);
        button(host, draw, origin);
        let Some((name, authors)) = found(host) else {
            return;
        };
        for (label, text) in [(NAME, name), (AUTHORS, authors)] {
            for (line, [x, y]) in label.lines(&text, |text| draw.text_width(text)) {
                let at = [origin[0] + x, origin[1] + y];
                draw.text_scaled(&line, at, 0xFF00_0000 | LABEL, false, label.scale);
            }
        }
    }
}

fn button(host: &dyn ClientHost, draw: &mut dyn DrawContext, origin: [f32; 2]) {
    let [x, y, w, h] = BUTTON;
    let [left, top] = [origin[0] + x, origin[1] + y];
    for piece in panel([w, h]) {
        let [u, v, pw, ph] = piece.from;
        let from = [u + DISABLED[0], v + DISABLED[1], pw, ph];
        let to = [
            left + piece.to[0],
            top + piece.to[1],
            piece.to[2],
            piece.to[3],
        ];
        draw.sprite(SHEET, from, to, None);
    }
    let key = "openblocks.gui.donationstation.donate";
    let text = host.translate(key).unwrap_or_default();
    let across = ((w - draw.text_width(&text)) / 2.0).trunc() + 1.0;
    let at = [left + across, top + BUTTON_TEXT];
    draw.text(&text, at, 0xFF00_0000 | LABEL, false);
}

/// What the screen says of the item in the slot; None without one.
fn found(host: &dyn ClientHost) -> Option<(String, String)> {
    let stack = host.screen_menu()?.slot(host, 0)??;
    let item = stack.item().id(host).to_string();
    let namespace = item.split(':').next().unwrap_or_default();
    let mods = host.mods();
    let from = mods
        .iter()
        .filter(|_| namespace != "minecraft")
        .find(|one| one.id() == namespace || one.namespaces().any(|own| own == namespace));
    Some(says(from.map(|one| (one.name(), one.authors()))))
}
