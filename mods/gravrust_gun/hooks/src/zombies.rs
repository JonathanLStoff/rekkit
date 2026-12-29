//! Zombies that use the gun in their main hand: now and then they pick up, drop or launch.

use crate::gun::{try_grab, try_launch};
use crate::held::holding;
use crate::held_gun::{SUPERCHARGED, is_gun};
use crate::hold;
use mod_api::*;

/// The zombie and all its kinds.
const ZOMBIES: [&str; 5] = [
    "minecraft:zombie",
    "minecraft:husk",
    "minecraft:drowned",
    "minecraft:zombie_villager",
    "minecraft:zombified_piglin",
];

/// How likely a zombie does something with its gun on a tick.
const ACT_CHANCE: f32 = 0.008;
/// How likely that is to drop or pick up; else it launches.
const GRAB_CHANCE: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    /// Drops what it holds, or picks something up when it holds nothing.
    DropOrGrab,
    Launch,
}

/// What a zombie does this tick. The second number is only drawn when it does something.
fn choose(first: f32, second: impl FnOnce() -> f32) -> Option<Action> {
    (first < ACT_CHANCE).then(|| {
        if second() < GRAB_CHANCE {
            Action::DropOrGrab
        } else {
            Action::Launch
        }
    })
}

/// The yaw in degrees that looks from `from` to `to`; None for straight up or down.
fn yaw_to(from: [f64; 3], to: [f64; 3]) -> Option<f32> {
    let (x, z) = (to[0] - from[0], to[2] - from[2]);
    (x.hypot(z) > 1.0e-4).then(|| (-x).atan2(z).to_degrees() as f32)
}

/// Any zombie may have a gun, so the ticks are always asked for.
pub fn entity_tick_listened(event: &mut EntityTickListenedEvent) {
    event.listened = true;
}

pub fn entity_tick_pre(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    if ZOMBIES.contains(&event.kind)
        && let Some(zombie) = host.entity(event.entity)
    {
        tick(host, zombie);
    }
}

fn tick(host: &mut dyn ServerHost, zombie: EntityRef) -> Option<()> {
    let gun = host
        .living(zombie)?
        .equipment(&*host, EquipmentSlot::MainHand)
        .filter(|stack| is_gun(&*host, stack))?;
    let uuid = zombie.uuid(host)?;
    let level = zombie.level(&*host)?;
    let action = level.with_random(host, |random| {
        let first = random.next_float();
        choose(first, || random.next_float())
    })?;
    // Its own statement: the lock must be free again before the game is asked anything.
    let holds = holding().held_by(uuid).is_some();
    match action {
        Some(Action::DropOrGrab) if holds => hold::lose(host, zombie),
        Some(Action::DropOrGrab) => {
            try_grab(host, zombie);
        }
        Some(Action::Launch) => {
            let supercharged = gun.item().id(&*host) == SUPERCHARGED;
            try_launch(host, zombie, supercharged);
        }
        None => {}
    }
    face_held(host, zombie, uuid, level)
}

/// Turns the zombie, body too, to what it holds.
fn face_held(
    host: &mut dyn ServerHost,
    zombie: EntityRef,
    uuid: u128,
    level: LevelRef,
) -> Option<()> {
    let thing = holding().held_by(uuid)?;
    let thing = level.entity_by_uuid(&*host, EntityUuid(thing))?;
    // Its middle is what hangs at the hold point: aiming higher would lift it every tick.
    let [low, high] = thing.bounding_box(&*host)?;
    let middle = std::array::from_fn(|i| (low[i] + high[i]) / 2.0);
    let yaw = yaw_to(zombie.eye_position(&*host)?, middle)?;
    if let Some(mob) = host.mob(zombie) {
        mob.look_at(host, middle);
    }
    if let Err(error) = zombie.set_body_yaw(host, yaw) {
        log::debug!("a zombie's body was not turned: {error:?}");
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mostly_does_nothing_and_draws_once() {
        for first in [0.008, 0.5, 0.999] {
            assert_eq!(choose(first, || panic!("drew a second number")), None);
        }
    }

    #[test]
    fn the_second_number_picks_the_action() {
        assert_eq!(choose(0.0, || 0.0), Some(Action::DropOrGrab));
        assert_eq!(choose(0.0079, || 0.599), Some(Action::DropOrGrab));
        assert_eq!(choose(0.0079, || 0.6), Some(Action::Launch));
        assert_eq!(choose(0.0, || 0.999), Some(Action::Launch));
    }

    #[test]
    fn yaw_is_the_games() {
        let from = [0.5, 65.0, 0.5];
        let close = |to, yaw: f32| (yaw_to(from, to).unwrap() - yaw).abs() < 1.0e-3;
        assert!(close([0.5, 60.0, 3.5], 0.0));
        assert!(close([-2.5, 65.0, 0.5], 90.0));
        assert!(close([3.5, 65.0, 0.5], -90.0));
        assert_eq!(yaw_to(from, [0.5, 70.0, 0.5]), None);
    }
}
