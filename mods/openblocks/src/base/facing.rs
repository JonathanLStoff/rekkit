//! Which side a block turns to the player who places it (`BlockUtils.get2dOrientation`).

/// The side towards a player who looks along `yaw`. Exactly between two sides it is the one
/// clockwise, for the original takes the floor of `yaw * 4 / 360 + 0.5`.
pub fn towards_player(yaw: f32) -> &'static str {
    let quarter = (f64::from(yaw * 4.0 / 360.0) + 0.5).floor() as i32;
    ["north", "east", "south", "west"][quarter.rem_euclid(4) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_faces_who_places_it() {
        let faces = [0.0, 90.0, 180.0, -180.0, -90.0, 725.0].map(towards_player);
        assert_eq!(faces, ["north", "east", "south", "south", "west", "north"]);
    }

    #[test]
    fn between_two_sides_it_is_the_one_clockwise() {
        let faces = [-45.0, 45.0, 135.0, -135.0].map(towards_player);
        assert_eq!(faces, ["north", "east", "south", "west"]);
    }
}
