use rekkit_core::side::Direction;

pub const BLOCK: &str = "thaumrust_3:arcane_bore_base";

pub const FACING: &str = "facing";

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
