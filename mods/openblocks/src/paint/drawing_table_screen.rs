//! The drawing table's screen (`GuiDrawingTable`, `ContainerDrawingTable`).

use super::buttons::Button;
use super::layers::Stencil;

pub const SIZE: [f32; 2] = [176.0, 172.0];
pub const SLOT: [f32; 2] = [80.0, 34.0];
pub const INVENTORY: [f32; 2] = [8.0, 90.0];

pub const BACK: Button = Button::around_icon(47.0, 32.0);
pub const NEXT: Button = Button::around_icon(108.0, 32.0);
pub const DRAW: Button = Button([68.0, 57.0, 40.0, 13.0]);
/// The arrow to the left on the sheet; the one to the right is the same, mirrored.
pub const ARROW: [f32; 4] = [0.0, 82.0, 16.0, 16.0];

/// What a press does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Another pattern is chosen, which only the screen knows.
    Choose(Stencil),
    Draw,
}

/// A press at `at` while `chosen` is the pattern; None beside the buttons.
pub fn press(at: [f32; 2], chosen: Stencil) -> Option<Press> {
    if BACK.holds(at) {
        Some(Press::Choose(step(chosen, Stencil::ALL.len() - 1)))
    } else if NEXT.holds(at) {
        Some(Press::Choose(step(chosen, 1)))
    } else {
        DRAW.holds(at).then_some(Press::Draw)
    }
}

/// `by` patterns further, round the end.
fn step(from: Stencil, by: usize) -> Stencil {
    Stencil::ALL[(from as usize + by) % Stencil::ALL.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: [f32; 2] = [55.0, 40.0];
    const RIGHT: [f32; 2] = [116.0, 40.0];

    #[test]
    fn the_arrows_go_round_all_patterns() {
        let first = Stencil::CreeperFace;
        assert_eq!(press(LEFT, first), Some(Press::Choose(Stencil::Balloon)));
        let mut chosen = first;
        for number in 1..=15 {
            let Some(Press::Choose(next)) = press(RIGHT, chosen) else {
                panic!("the arrow chooses");
            };
            assert_eq!(next.number(), number % 15);
            assert_eq!(press(LEFT, next), Some(Press::Choose(chosen)));
            chosen = next;
        }
        assert_eq!(chosen, first);
    }

    #[test]
    fn the_button_draws_and_the_slot_does_not() {
        assert_eq!(press([88.0, 63.0], Stencil::Hole), Some(Press::Draw));
        assert_eq!(press([88.0, 40.0], Stencil::Hole), None);
    }
}
