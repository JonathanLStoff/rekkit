//! The projector's screen (`GuiProjector`, `ContainerProjector`): where its parts are.

pub const SIZE: [f32; 2] = [176.0, 234.0];
pub const SLOT: [f32; 2] = [79.0, 130.0];
pub const INVENTORY: [f32; 2] = [8.0, 152.0];
/// Where the map is seen: left, top, width, height.
pub const VIEW: [f32; 4] = [8.0, 8.0, 160.0, 138.0];
/// The button that turns the map by -1 and the one that turns it by 1.
pub const BUTTONS: [[f32; 2]; 2] = [[7.0, 130.0], [152.0, 130.0]];
pub const BUTTON: f32 = 13.0;

/// The button at a place of the screen.
pub fn button(at: [f32; 2]) -> Option<i32> {
    let is_in = |corner: &[f32; 2]| (0..2).all(|i| (0.0..BUTTON).contains(&(at[i] - corner[i])));
    Some(BUTTONS.iter().position(is_in)? as i32)
}

/// By how many quarters a button turns the map.
pub fn turn_of(button: i32) -> Option<i32> {
    match button {
        0 => Some(-1),
        1 => Some(1),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buttons_are_where_they_are_drawn() {
        let turn = |at| button(at).and_then(turn_of);
        assert_eq!(turn([13.0, 136.0]), Some(-1));
        assert_eq!(turn([158.0, 136.0]), Some(1));
        assert_eq!(turn([7.0, 130.0]), Some(-1));
        assert_eq!(turn([20.0, 136.0]), None);
        assert_eq!(turn([88.0, 138.0]), None);
        assert_eq!(turn_of(7), None);
    }
}
