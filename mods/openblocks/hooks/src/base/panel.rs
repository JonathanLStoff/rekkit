//! The original library's grey panel, slot frames and texts of a screen (`BaseGuiContainer`).

use mod_api::*;
use ox::redstone::bigbutton_screen::{Piece, panel, player_slots, slot_frame};
use rekkit_hooks::page::LABEL;

const SHEET: &str = "openblocks:gui/components";

/// A screen of the library: its size, its title's lang key, the frames of its own slots and where
/// the player's slots begin.
pub struct Panel<'a> {
    pub size: [f32; 2],
    pub title: &'a str,
    pub frames: &'a [Piece],
    pub inventory: [f32; 2],
}

/// Where a title begins: half the screen and half the text are whole numbers, each for itself.
pub fn title_left(screen: f32, title: f32) -> f32 {
    (screen / 2.0).floor() - (title / 2.0).floor()
}

impl Panel<'_> {
    pub fn draw(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext, origin: [f32; 2]) {
        let players = player_slots(self.inventory).map(slot_frame);
        let frames = self.frames.iter().copied().chain(players);
        for Piece { from, to } in panel(self.size).into_iter().chain(frames) {
            let to = [origin[0] + to[0], origin[1] + to[1], to[2], to[3]];
            draw.sprite(SHEET, from, to, None);
        }
        let say = |key: &str| host.translate(key).unwrap_or_default();
        let title = say(self.title);
        let left = title_left(self.size[0], draw.text_width(&title));
        let mut text = |text: &str, [x, y]: [f32; 2]| {
            let at = [origin[0] + x, origin[1] + y];
            draw.text(text, at, 0xFF00_0000 | LABEL, false);
        };
        text(&title, [left, 6.0]);
        // "Inventory" stands 94 above the foot of every screen of the library.
        text(&say("container.inventory"), [8.0, self.size[1] - 94.0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_of_odd_width_stands_half_a_pixel_right_of_the_middle() {
        assert_eq!(title_left(176.0, 54.0), 61.0);
        assert_eq!(title_left(176.0, 49.0), 64.0);
    }
}
