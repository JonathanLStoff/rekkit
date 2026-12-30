//! Tasty clay (`ItemTastyClay`): what one portion adds to a player's bricks (`bricks`). The food
//! itself is the item's data.

/// The kind of the item's consume effect.
pub const EFFECT: &str = "openblocks:brick";

pub fn eaten(bricks: i32) -> i32 {
    bricks.saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_portion_is_a_brick() {
        assert_eq!(eaten(0), 1);
        assert_eq!(eaten(i32::MAX), i32::MAX);
    }
}
