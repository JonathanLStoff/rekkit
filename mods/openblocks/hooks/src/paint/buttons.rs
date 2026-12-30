//! Draws the buttons of the original library's screens.

use mod_api::*;
use ox::paint::buttons::Button;
use rekkit_hooks::page::LABEL;

const SHEET: &str = "openblocks:gui/components";

/// A screen while its buttons are drawn: where it is and what the mouse does.
pub struct Buttons<'a> {
    pub host: &'a dyn ClientHost,
    pub origin: [f32; 2],
}

impl Buttons<'_> {
    /// Whether the mouse is over `button` and its left button down.
    fn pressed(&self, button: Button) -> bool {
        let [x, y] = self.host.cursor();
        button.holds([x - self.origin[0], y - self.origin[1]])
            && matches!(
                self.host.mapping_physical_down("key.attack"),
                Ok(Some(true))
            )
    }

    fn button(&self, draw: &mut dyn DrawContext, button: Button) -> bool {
        let pressed = self.pressed(button);
        for piece in button.pieces(pressed) {
            let [x, y, w, h] = piece.to;
            let to = [self.origin[0] + x, self.origin[1] + y, w, h];
            draw.sprite(SHEET, piece.from, to, None);
        }
        pressed
    }

    /// A button with the picture `from` of the sheet, or its mirror image.
    pub fn icon(&self, draw: &mut dyn DrawContext, button: Button, from: [f32; 4], mirrored: bool) {
        let pressed = self.button(draw, button);
        let [x, y, w, h] = button.icon(pressed);
        let [left, top] = [self.origin[0] + x, self.origin[1] + y];
        if !mirrored {
            draw.sprite(SHEET, from, [left, top, w, h], None);
            return;
        }
        for column in 0..from[2] as u8 {
            let column = f32::from(column);
            let part = [from[0] + from[2] - 1.0 - column, from[1], 1.0, from[3]];
            draw.sprite(SHEET, part, [left + column, top, 1.0, h], None);
        }
    }

    pub fn text(&self, draw: &mut dyn DrawContext, button: Button, text: &str) {
        let pressed = self.button(draw, button);
        let [x, y] = button.text(draw.text_width(text), pressed);
        let at = [self.origin[0] + x, self.origin[1] + y];
        draw.text(text, at, 0xFF00_0000 | LABEL, false);
    }
}
