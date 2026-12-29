//! Pulling from a distance, while use stays down after a pick up that found nothing.

use crate::flying_block::{PULLED_AGE, set_age, take_block};
use crate::gun::{PICK_UP_SOUND, block_passes, can_pay, is_full_cube, pay, play_at};
use crate::held::{holding, measured_position};
use crate::held_gun::{SUPERCHARGED, is_gun};
use crate::hold::distance;
use crate::settings::settings;
use crate::targeting::{Target, can_grab, look_target};
use mod_api::*;

/// From here on, feet to the thing's measured position, the thing is held.
const HELD_WITHIN: f64 = 4.0;
/// Fuel is taken when the game time divides by this.
const FUEL_EVERY: i64 = 10;
const PULLABLE_SHAPES: &str = "gravrust_gun:pullable_shapes";

/// How strongly one of the guns pulls.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pull {
    /// How far it reaches, in blocks.
    range: f64,
    strength: f64,
}

const NORMAL: Pull = Pull {
    range: 10.0,
    strength: 0.01,
};
const CHARGED: Pull = Pull {
    range: 15.0,
    strength: 0.02,
};

impl Pull {
    /// What one tick adds to the velocity of a thing `distance` away, when `way` leads from
    /// it to the player.
    fn added(self, way: [f64; 3], distance: f64) -> [f64; 3] {
        way.map(|along| along * self.strength * self.range / distance)
    }
}

/// From a thing to the player: to their feet for x and z, for y from its middle to the eyes.
fn way(feet: [f64; 3], eye_y: f64, thing: [f64; 3], [low, high]: [[f64; 3]; 2]) -> [f64; 3] {
    [
        feet[0] - thing[0],
        eye_y - (low[1] + high[1]) / 2.0,
        feet[2] - thing[2],
    ]
}

/// What a level's tick does with a puller.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Turn {
    Pull,
    /// They are in another level: that one's tick is theirs.
    Skip,
    /// They have changed level since they began.
    End,
}

/// `before` is the level they pulled in until now, None on the first tick of a pull.
fn turn<L: PartialEq>(before: Option<L>, now: L, ticking: L) -> Turn {
    let moved = before.as_ref().is_some_and(|before| *before != now);
    if now == ticking {
        if moved { Turn::End } else { Turn::Pull }
    } else if moved && before == Some(ticking) {
        Turn::End
    } else {
        Turn::Skip
    }
}

/// One tick for everyone who pulls in `level`, after everything held there has been moved.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    // Its own statement: the lock must be free again before the game is asked anything.
    let pulling: Vec<u128> = holding().pulling.iter().copied().collect();
    for uuid in pulling {
        // Players are found in any level.
        let player = host.player(uuid).map(PlayerRef::entity);
        let now = player.and_then(|player| player.level(&*host));
        let (Some(player), Some(now)) = (player, now) else {
            end(uuid);
            continue;
        };
        let before = holding().pulling_in.get(&uuid).copied();
        match turn(before, now.dimension(), level.dimension()) {
            Turn::Skip => continue,
            Turn::End => {
                log::debug!("the pull of {uuid:x} ends: they changed level");
                end(uuid);
                continue;
            }
            Turn::Pull => {}
        }
        {
            let mut holding = holding();
            holding.pulling_seen.see(uuid);
            holding.pulling_in.insert(uuid, now.dimension());
        }
        match gun_in_hand(&*host, player) {
            Some(supercharged) => {
                pull(host, uuid, level, player, supercharged);
            }
            None => end(uuid),
        }
    }
}

fn end(player: u128) {
    let mut holding = holding();
    holding.pulling.remove(&player);
    holding.pulling_in.remove(&player);
}

/// Whether the gun in `player`'s main hand is the supercharged one; None without a gun.
fn gun_in_hand(host: &dyn ServerHost, player: EntityRef) -> Option<bool> {
    let hand = host
        .living(player)?
        .equipment(host, EquipmentSlot::MainHand)?;
    is_gun(host, &hand).then(|| hand.item().id(host) == SUPERCHARGED)
}

/// None when nothing happened this tick; the player goes on pulling all the same.
fn pull(
    host: &mut dyn ServerHost,
    uuid: u128,
    level: LevelRef,
    player: EntityRef,
    supercharged: bool,
) -> Option<()> {
    let gun = if supercharged { CHARGED } else { NORMAL };
    match look_target(&*host, player, gun.range) {
        Target::Entity(entity) if can_grab(&*host, entity) => {
            if !fuel(host, level, player) {
                return None;
            }
            set_age(host, entity, PULLED_AGE);
            pull_entity(host, uuid, level, player, entity, gun)
        }
        Target::Block(pos) if supercharged && can_tear_out(&*host, level, pos) => {
            // Known to be there before the block goes, taken only once it did.
            if !can_pay(&*host, player) {
                return None;
            }
            let block = take_block(host, level, pos)?;
            fuel(host, level, player);
            set_age(host, block, PULLED_AGE);
            Some(())
        }
        _ => None,
    }
}

fn pull_entity(
    host: &mut dyn ServerHost,
    uuid: u128,
    level: LevelRef,
    player: EntityRef,
    entity: EntityRef,
    gun: Pull,
) -> Option<()> {
    let feet = player.position(&*host)?;
    let at = entity.position(&*host)?;
    let off = distance(feet, measured_position(&*host, entity)?);
    if off <= HELD_WITHIN {
        let thing = entity.uuid(host)?;
        {
            let mut holding = holding();
            holding.set_held(uuid, Some(thing));
            holding.pulling.remove(&uuid);
            holding.pulling_in.remove(&uuid);
        }
        play_at(host, player, level, PICK_UP_SOUND);
        return Some(());
    }
    let eyes = player.eye_position(&*host)?;
    let added = gun.added(way(feet, eyes[1], at, entity.bounding_box(&*host)?), off);
    // A player's own client moves them, so it has to be told.
    let pulled = host.living(entity).and_then(|living| living.player(&*host));
    let moved = match pulled {
        Some(pulled) => {
            let before = entity.velocity(&*host)?;
            pulled.set_velocity(host, std::array::from_fn(|i| before[i] + added[i]))
        }
        None => entity.push(host, added),
    };
    moved.then_some(())
}

/// Whether the supercharged gun may tear out the block at `pos`: the rules of a near pick
/// up, but fewer shapes.
fn can_tear_out(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> bool {
    settings().charged_grabbing
        && block_passes(host, level, pos)
        && has_pullable_shape(host, level, pos).unwrap_or(false)
}

fn has_pullable_shape(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let block = level.block(host, pos)?;
    Some(is_full_cube(host, level, pos)? || host.block_in_tag(block, PULLABLE_SHAPES) == Some(true))
}

/// The fuel for one tick: it must be there every tick, but is taken only on some.
fn fuel(host: &mut dyn ServerHost, level: LevelRef, player: EntityRef) -> bool {
    if level.game_time(&*host).is_some_and(takes_fuel) {
        pay(host, player, false)
    } else {
        can_pay(&*host, player)
    }
}

fn takes_fuel(game_time: i64) -> bool {
    game_time % FUEL_EVERY == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(got: [f64; 3], want: [f64; 3]) {
        for i in 0..3 {
            assert!((got[i] - want[i]).abs() < 1.0e-9, "{got:?} is not {want:?}");
        }
    }

    #[test]
    fn only_the_level_a_puller_is_in_pulls() {
        assert_eq!(turn(None, "nether", "overworld"), Turn::Skip);
        assert_eq!(turn(None, "nether", "nether"), Turn::Pull);
        assert_eq!(turn(Some("nether"), "nether", "overworld"), Turn::Skip);
        assert_eq!(turn(Some("nether"), "nether", "nether"), Turn::Pull);
    }

    #[test]
    fn a_change_of_level_ends_the_pull_whichever_ticks_first() {
        assert_eq!(turn(Some("overworld"), "nether", "overworld"), Turn::End);
        assert_eq!(turn(Some("overworld"), "nether", "nether"), Turn::End);
        assert_eq!(turn(Some("overworld"), "nether", "end"), Turn::Skip);
    }

    #[test]
    fn each_gun_adds_its_own_velocity() {
        // 8 blocks off: 0.01 * 10 / 8 and 0.02 * 15 / 8 of the way.
        close(NORMAL.added([8.0, 1.0, -4.0], 8.0), [0.1, 0.0125, -0.05]);
        close(CHARGED.added([8.0, 1.0, -4.0], 8.0), [0.3, 0.0375, -0.15]);
    }

    #[test]
    fn a_straight_pull_is_as_strong_from_anywhere() {
        close(NORMAL.added([5.0, 0.0, 0.0], 5.0), [0.1, 0.0, 0.0]);
        close(NORMAL.added([10.0, 0.0, 0.0], 10.0), [0.1, 0.0, 0.0]);
        close(CHARGED.added([0.0, 0.0, 14.0], 14.0), [0.0, 0.0, 0.3]);
    }

    #[test]
    fn the_way_goes_from_its_middle_to_eye_height() {
        let bounds = [[7.55, 64.0, -0.45], [8.45, 65.0, 0.45]];
        close(
            way([0.0, 64.0, 2.0], 65.62, [8.0, 64.0, 0.0], bounds),
            [-8.0, 1.12, 2.0],
        );
    }

    #[test]
    fn fuel_goes_every_tenth_tick() {
        assert_eq!((1..=30).filter(|&time| takes_fuel(time)).count(), 3);
        assert!(takes_fuel(20));
        assert!(!takes_fuel(21));
    }
}
