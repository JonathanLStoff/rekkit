//! The rotating elevator (`BlockElevatorRotating`): how it is placed, and where it turns a player.

/// The side it turns to a player who places it and looks along `yaw`.
pub fn placed_facing(yaw: f32) -> &'static str {
    let quarter = (yaw / 90.0).round() as i32;
    ["north", "east", "south", "west"][quarter.rem_euclid(4) as usize]
}

/// The yaw of a player who arrives: they look the way it faces. None for a direction it cannot have.
///
/// The original's `getYaw` gives a side the yaw of the opposite one (north 0, east 90), and asks for
/// the side behind the facing one (`getOrientation(meta).north()`).
pub fn turns_to(facing: &str) -> Option<f32> {
    match facing {
        "south" => Some(0.0),
        "west" => Some(90.0),
        "north" => Some(180.0),
        "east" => Some(-90.0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_who_places_it() {
        assert_eq!(placed_facing(0.0), "north");
        assert_eq!(placed_facing(90.0), "east");
        assert_eq!(placed_facing(180.0), "south");
        assert_eq!(placed_facing(-180.0), "south");
        assert_eq!(placed_facing(-90.0), "west");
        assert_eq!(placed_facing(725.0), "north");
    }

    #[test]
    fn who_arrives_looks_back_at_where_the_placer_stood() {
        for yaw in [0.0_f32, 90.0, 180.0, -90.0] {
            let turned = turns_to(placed_facing(yaw)).unwrap();
            assert_eq!((turned - yaw).rem_euclid(360.0), 180.0);
        }
        assert_eq!(turns_to("up"), None);
    }
}
