//! The drawing table (`TileEntityDrawingTable`): makes stencils of a chosen pattern out of
//! unprepared ones.

use super::layers::Stencil;

pub const UNPREPARED: &str = "openblocks:unprepared_stencil";

/// `craft`: what the stack in the slot, `item`, becomes when `button` is pressed; the number of
/// items stays. None where nothing happens. A client may send any number.
pub fn drawn(item: &str, button: i32) -> Option<Stencil> {
    let pattern = Stencil::of_number(u32::try_from(button).ok()?)?;
    (item == UNPREPARED).then_some(pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_unprepared_stencil_is_drawn_on() {
        assert_eq!(drawn(UNPREPARED, 0), Some(Stencil::CreeperFace));
        assert_eq!(drawn(UNPREPARED, 14), Some(Stencil::Balloon));
        assert_eq!(drawn("openblocks:stencil", 1), None);
        assert_eq!(drawn("minecraft:stone", 1), None);
    }

    #[test]
    fn a_number_without_a_pattern_does_nothing() {
        for button in [-1, 15, i32::MIN, i32::MAX] {
            assert_eq!(drawn(UNPREPARED, button), None);
        }
    }
}
