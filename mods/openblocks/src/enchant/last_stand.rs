//! `LastStandEnchantmentsHandler`: a hit that would leave less than one health costs experience
//! instead.

use crate::base::config::last_stand_cost;

pub const ID: &str = "openblocks:last_stand";

/// The health a saved player has.
pub const SAVED: f32 = 1.0;

/// A hit on its way to a player: armour and magic have had their part of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub damage: f32,
    pub health: f32,
    pub absorption: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Save {
    /// The experience points it costs.
    pub points: i32,
    /// What is left of the damage. The absorption takes its part of a hit first, saved or not, and
    /// the health above 1 goes too.
    pub damage: f32,
}

/// None when the hit goes through: `levels` is the sum over the armour, `points` all the
/// experience of the player.
pub fn save(hit: Hit, levels: u32, points: i32) -> Option<Save> {
    if levels == 0 {
        return None;
    }
    let absorbed = hit.damage.min(hit.absorption).max(0.0);
    let damage = hit.damage - absorbed;
    if hit.health - damage >= SAVED {
        return None;
    }
    let cost = last_stand_cost(hit.health.into(), damage.into(), levels.into()) as f32;
    // A cost that is no number saves nobody.
    (points as f32 >= cost).then(|| Save {
        points: cost as i32,
        damage: absorbed + (hit.health - SAVED).max(0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare(health: f32, damage: f32) -> Hit {
        Hit {
            damage,
            health,
            absorption: 0.0,
        }
    }

    fn cost(hit: Hit, levels: u32) -> Option<i32> {
        save(hit, levels, i32::MAX).map(|it| it.points)
    }

    #[test]
    fn costs() {
        assert_eq!(cost(bare(5.0, 6.0), 1), Some(100));
        assert_eq!(cost(bare(5.0, 6.0), 2), Some(50));
        assert_eq!(cost(bare(0.5, 0.5), 1), Some(50));
        assert_eq!(cost(bare(0.5, 0.5), 2), Some(25));
        assert_eq!(cost(bare(20.0, 19.0625), 8), Some(1));
    }

    #[test]
    fn a_part_of_a_point_is_needed_and_not_taken() {
        let hit = bare(5.0, 6.0);
        assert_eq!(save(hit, 8, 12), None);
        assert_eq!(save(hit, 8, 13).map(|it| it.points), Some(12));
    }

    #[test]
    fn a_hit_that_leaves_one_health_costs_nothing() {
        assert_eq!(cost(bare(20.0, 19.0), 2), None);
        assert_eq!(cost(bare(20.0, 3.0), 2), None);
        assert_eq!(cost(bare(5.0, 6.0), 0), None);
    }

    #[test]
    fn one_health_is_left() {
        let hit = bare(20.0, 24.0);
        assert_eq!(hit.health - save(hit, 2, 135).unwrap().damage, SAVED);
        assert_eq!(save(bare(0.5, 3.0), 2, 1000).unwrap().damage, 0.0);
    }

    #[test]
    fn absorption_goes_first() {
        let hit = Hit {
            absorption: 4.0,
            ..bare(20.0, 23.0)
        };
        assert_eq!(cost(hit, 1), None);
        let deadly = Hit {
            damage: 24.0,
            ..hit
        };
        assert_eq!(
            save(deadly, 1, 50),
            Some(Save {
                points: 50,
                damage: 23.0
            })
        );
    }

    #[test]
    fn nobody_can_pay_for_the_kill_command() {
        assert_eq!(save(bare(20.0, f32::MAX), 8, i32::MAX), None);
    }
}
