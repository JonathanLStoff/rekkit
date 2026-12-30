//! The magic item and the following item: what an explosion takes from their health (`EntitySpecialItem#a` takes
//! any damage, and the original game's blast decides how much there is).

/// The damage of a blast of `power` (4 for TNT) at `distance` blocks. `exposure` is the part of the item the blast
/// sees, from 0 to 1. None out of its reach, which is twice its power.
pub fn blast_damage(distance: f64, power: f64, exposure: f64) -> Option<i32> {
    let reach = power * 2.0;
    if reach <= 0.0 || distance > reach {
        return None;
    }
    let force = (1.0 - distance / reach) * exposure;
    Some(((force * force + force) / 2.0 * 8.0 * reach + 1.0) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blast_hurts_less_with_distance_and_not_past_its_reach() {
        assert_eq!(blast_damage(0.0, 4.0, 1.0), Some(65));
        assert_eq!(blast_damage(4.0, 4.0, 1.0), Some(25));
        assert_eq!(blast_damage(8.0, 4.0, 1.0), Some(1));
        assert_eq!(blast_damage(8.1, 4.0, 1.0), None);
    }

    #[test]
    fn a_wall_leaves_one_point_of_damage() {
        assert_eq!(blast_damage(1.0, 4.0, 0.0), Some(1));
        assert_eq!(blast_damage(0.0, 0.0, 1.0), None);
    }
}
