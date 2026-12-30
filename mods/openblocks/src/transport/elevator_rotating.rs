//! The rotating elevator (`BlockElevatorRotating`): where it turns a player.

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
    use crate::base::facing::towards_player;

    #[test]
    fn who_arrives_looks_back_at_where_the_placer_stood() {
        for yaw in [0.0_f32, 90.0, 180.0, -90.0] {
            let turned = turns_to(towards_player(yaw)).unwrap();
            assert_eq!((turned - yaw).rem_euclid(360.0), 180.0);
        }
        assert_eq!(turns_to("up"), None);
    }
}
