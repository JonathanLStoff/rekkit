#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub facing: &'static str,
    pub half: &'static str,
}

pub fn placed(face: &str, height: f64) -> Option<Placed> {
    let facing = match face {
        "north" => "south",
        "south" => "north",
        "west" => "east",
        "east" => "west",
        _ => return None,
    };
    let half = if height > 0.5 { "top" } else { "bottom" };
    Some(Placed { facing, half })
}

pub fn falls(facing: Option<&str>, side: &str, holds: bool) -> bool {
    facing == Some(side) && !holds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hangs_from_the_clicked_block() {
        let facing = |face| placed(face, 0.2).map(|state| state.facing);
        assert_eq!(facing("north"), Some("south"));
        assert_eq!(facing("south"), Some("north"));
        assert_eq!(facing("west"), Some("east"));
        assert_eq!(facing("east"), Some("west"));
    }

    #[test]
    fn a_floor_or_a_ceiling_takes_none() {
        assert_eq!(placed("up", 0.5), None);
        assert_eq!(placed("down", 0.5), None);
    }

    #[test]
    fn the_upper_half_of_a_face_gives_a_plate_at_the_top() {
        let half = |height| placed("north", height).map(|state| state.half);
        assert_eq!(half(0.5), Some("bottom"));
        assert_eq!(half(0.51), Some("top"));
    }

    #[test]
    fn falls_only_with_the_block_that_holds_it() {
        assert!(falls(Some("south"), "south", false));
        assert!(!falls(Some("south"), "south", true));
        assert!(!falls(Some("south"), "up", false));
        assert!(!falls(None, "south", false));
    }
}
