//! Arcane bore base (`TileArcaneBoreBase`, `BlockWoodenDevice` meta 4): it keeps only the side the dug items leave
//! by. The bore on it reads the base's power itself (`arcane_bore::base_pos`).

use rekkit_core::side::Direction;

pub const BLOCK: &str = "thaumrust_3:arcane_bore_base";

/// The state property with the side items leave by. North is the default.
pub const FACING: &str = "facing";

/// Whether a casting wand used on the `clicked` side turns the base to it (`ItemWandCasting:200`): never up or down.
pub fn turns(clicked: Direction) -> bool {
    !matches!(clicked, Direction::Up | Direction::Down)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_turns_to_the_four_sides_only() {
        for side in Direction::ALL {
            assert_eq!(turns(side), side.offset()[1] == 0);
        }
    }
}
