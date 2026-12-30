//! The buttons of the original library's screens (`GuiComponentButton`, `GuiComponentIconButton`,
//! `GuiComponentTextButton`).

use crate::redstone::bigbutton_screen::{panel, Piece};

/// Where the sheet has the box of a button, from where it has the panel's.
const UP: [f32; 2] = [0.0, 5.0];
const DOWN: [f32; 2] = [20.0, 5.0];

/// A button at `[x, y, w, h]` of its screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Button(pub [f32; 4]);

impl Button {
    /// One around a 16 by 16 picture.
    pub const fn around_icon(x: f32, y: f32) -> Self {
        Self([x, y, 20.0, 20.0])
    }

    pub fn holds(self, [x, y]: [f32; 2]) -> bool {
        let [left, top, w, h] = self.0;
        (left..left + w).contains(&x) && (top..top + h).contains(&y)
    }

    /// Its box; `pressed` while the mouse holds it down.
    pub fn pieces(self, pressed: bool) -> [Piece; 9] {
        let [left, top, w, h] = self.0;
        let [right, down] = if pressed { DOWN } else { UP };
        panel([w, h]).map(|piece| {
            let [u, v, pw, ph] = piece.from;
            let [x, y, to_w, to_h] = piece.to;
            Piece {
                from: [u + right, v + down, pw, ph],
                to: [left + x, top + y, to_w, to_h],
            }
        })
    }

    /// Where the picture in it stands.
    pub fn icon(self, pressed: bool) -> [f32; 4] {
        let [left, top, ..] = self.0;
        let in_by = if pressed { 3.0 } else { 2.0 };
        [left + in_by, top + in_by, 16.0, 16.0]
    }

    /// Where its text begins, `width` wide.
    pub fn text(self, width: f32, pressed: bool) -> [f32; 2] {
        let [left, top, w, _] = self.0;
        let in_by = if pressed { 1.0 } else { 0.0 };
        let across = ((w - width) / 2.0).trunc() + 1.0;
        [left + across + in_by, top + 3.0 + in_by]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_ends_before_its_far_edge() {
        let button = Button::around_icon(47.0, 32.0);
        assert!(button.holds([47.0, 32.0]));
        assert!(button.holds([66.9, 51.9]));
        assert!(!button.holds([67.0, 40.0]));
        assert!(!button.holds([50.0, 31.9]));
    }

    #[test]
    fn what_is_in_a_pressed_button_moves_by_a_pixel() {
        let button = Button([68.0, 57.0, 40.0, 13.0]);
        assert_eq!(button.text(23.0, false), [77.0, 60.0]);
        assert_eq!(button.text(23.0, true), [78.0, 61.0]);
        assert_eq!(button.icon(true)[..2], [71.0, 60.0]);
        assert_eq!(button.pieces(true)[5].from, [20.0, 10.0, 4.0, 4.0]);
        assert_eq!(button.pieces(false)[5].to, [68.0, 57.0, 4.0, 4.0]);
    }
}
