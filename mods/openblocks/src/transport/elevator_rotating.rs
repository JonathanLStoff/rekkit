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
