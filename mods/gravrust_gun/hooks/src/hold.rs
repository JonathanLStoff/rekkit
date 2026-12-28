//! What happens to held things each tick, and letting them go.

use crate::gun::{is_player, play_at};
use crate::held::{holding, move_to_hold_point};
use crate::held_gun::is_gun;
use crate::pull;
use crate::spiders;
use crate::thrown;
use crate::travel::stays_held;
use gravity::rules::{fireball_acceleration, hold_point};
use mod_api::*;

/// An enderman further than this from the hold point has teleported away.
const ENDERMAN_ESCAPE: f64 = 6.0;
/// Set each tick, so that a held thing never enters a portal by itself.
const PORTAL_COOLDOWN: i32 = 5;

const DROP_SOUND: &str = "gravrust_gun:drop";
const FALLING_BLOCK: &str = "minecraft:falling_block";
const FIREBALLS: [&str; 4] = [
    "minecraft:fireball",
    "minecraft:small_fireball",
    "minecraft:dragon_fireball",
    "minecraft:wither_skull",
];

/// What decides whether a holder keeps what they hold, when both are in the same level.
/// The health of a held mob does not: it hangs until it is removed.
#[derive(Clone, Copy, Debug)]
struct Grip {
    holder_alive: bool,
    gun_in_hand: bool,
    /// The holder rides the held thing.
    ridden: bool,
    /// The held thing is a player who died: once back they have the same UUID.
    dead_player: bool,
    /// How far a held enderman is from the hold point; None for anything else.
    enderman_off: Option<f64>,
}

impl Grip {
    fn holds(self) -> bool {
        self.holder_alive
            && self.gun_in_hand
            && !self.ridden
            && !self.dead_player
            && self.enderman_off.is_none_or(|off| off <= ENDERMAN_ESCAPE)
    }
}

pub fn server_tick(host: &mut dyn ServerHost, event: &ServerTickEvent<'_>) {
    if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
        return;
    }
    // Its own statement: the lock must be free again before the game is asked anything.
    let pairs = holding().pairs();
    for (holder, thing) in pairs {
        // An earlier pair's move may have ended this one.
        let still = holding().held_by(holder) == Some(thing);
        if !still {
            continue;
        }
        let together = hold(host, holder, thing);
        // A holder on the way to another level is not let go of for being apart.
        if !stays_held(holder, together) {
            let_go(host, holder);
        }
    }
    after_holding(host);
}

/// Runs once a tick when everything held has been moved: the thrown things, the pull and then
/// the spiders are done from here.
fn after_holding(host: &mut dyn ServerHost) {
    thrown::tick(host);
    pull::tick(host);
    spiders::tick(host);
}

/// Asks for each entity's tick only while something is held.
pub fn entity_tick_listened(event: &mut EntityTickListenedEvent) {
    event.listened |= holding().holds_any();
}

/// A held vanilla falling block does not tick, so it neither ages nor lands. That skips its
/// move as well, which is done here instead.
pub fn entity_tick_pre(host: &mut dyn ServerHost, event: &mut EntityTickPreEvent<'_>) -> Flow {
    if event.kind != FALLING_BLOCK {
        return Flow::Continue;
    }
    let Some(entity) = host.entity(event.entity) else {
        return Flow::Continue;
    };
    let held = entity
        .uuid(host)
        .is_some_and(|uuid| holding().is_held(uuid));
    if held {
        event.cancelled = true;
        if let Some(velocity) = entity.velocity(&*host) {
            entity.displace(host, velocity, MoveCause::SelfMovement);
        }
    }
    Flow::Continue
}

/// Lets go of what `holder` holds and leaves it its velocity, so a quick turn flings it.
/// Nothing happens, and nothing is heard, when they hold nothing.
pub fn drop(host: &mut dyn ServerHost, holder: EntityRef, with_sound: bool) {
    let Some(uuid) = holder.uuid(host) else {
        return;
    };
    send_off_fireball(host, uuid);
    if with_sound {
        lose(host, holder);
    } else {
        let_go(host, uuid);
    }
}

/// Lets go of what `holder` holds, as it is, with the drop sound.
pub fn lose(host: &mut dyn ServerHost, holder: EntityRef) {
    if let Some(uuid) = holder.uuid(host)
        && let_go(host, uuid)
        && let Some(level) = holder.level(&*host)
    {
        play_at(host, holder, level, DROP_SOUND);
    }
}

/// Speeds up the fireball `holder` holds, if it is one. Only a player's drop does: one let go for
/// another reason just keeps its velocity.
fn send_off_fireball(host: &mut dyn ServerHost, holder: u128) {
    let held = holding().held_by(holder);
    // The engine keeps a fireball going along its velocity, but has no call for its
    // acceleration: it gets the first tick of the original's here.
    if let Some((_, entity)) = held.and_then(|thing| find(&*host, thing))
        && is_one_of(&*host, entity, &FIREBALLS)
        && let Some(velocity) = entity.velocity(&*host)
    {
        entity.push(host, fireball_acceleration(velocity));
    }
}

/// True when `holder` held something.
pub fn let_go(host: &mut dyn ServerHost, holder: u128) -> bool {
    let thing = holding().set_held(holder, None);
    let Some(thing) = thing else {
        return false;
    };
    // In any level: it may be let go because it is in another one.
    if let Some((_, entity)) = find(&*host, thing) {
        entity.set_portal_cooldown(host, 0);
    }
    true
}

pub fn find(host: &dyn ServerHost, uuid: u128) -> Option<(LevelRef, EntityRef)> {
    host.levels().list_levels().into_iter().find_map(|level| {
        let entity = level.entity_by_uuid(host, EntityUuid(uuid))?;
        Some((level, entity))
    })
}

pub fn is_one_of(host: &dyn ServerHost, entity: EntityRef, kinds: &[&str]) -> bool {
    entity
        .kind(host)
        .is_some_and(|kind| kinds.contains(&&*kind.id(host)))
}

/// Holds `thing` for one more tick. False when it has to be let go.
fn hold(host: &mut dyn ServerHost, holder: u128, thing: u128) -> bool {
    let Some((level, holder)) = find(&*host, holder) else {
        return false;
    };
    // Finds a dying mob too, but nothing removed or in another level.
    let Some(entity) = level.entity_by_uuid(&*host, EntityUuid(thing)) else {
        return false;
    };
    if !grip(&*host, holder, entity).holds() {
        return false;
    }
    // Refused for a kind the engine does not move: it stays held where it is.
    move_to_hold_point(host, holder, entity);
    entity.set_portal_cooldown(host, PORTAL_COOLDOWN);
    true
}

fn grip(host: &dyn ServerHost, holder: EntityRef, entity: EntityRef) -> Grip {
    let gun_in_hand = host
        .living(holder)
        .and_then(|living| living.equipment(host, EquipmentSlot::MainHand))
        .is_some_and(|stack| is_gun(host, &stack));
    let enderman_off = is_one_of(host, entity, &["minecraft:enderman"])
        .then(|| off_hold_point(host, holder, entity))
        .flatten();
    Grip {
        holder_alive: holder.is_alive(host) == Some(true),
        gun_in_hand,
        ridden: holder.vehicle(host) == Some(entity),
        dead_player: is_player(host, entity) && entity.is_alive(host) != Some(true),
        enderman_off,
    }
}

fn off_hold_point(host: &dyn ServerHost, holder: EntityRef, entity: EntityRef) -> Option<f64> {
    let [yaw, pitch] = holder.rotation(host)?;
    let point = hold_point(holder.eye_position(host)?, yaw.into(), pitch.into());
    Some(distance(entity.position(host)?, point))
}

pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELD: Grip = Grip {
        holder_alive: true,
        gun_in_hand: true,
        ridden: false,
        dead_player: false,
        enderman_off: None,
    };

    #[test]
    fn holds_while_nothing_is_wrong() {
        assert!(HELD.holds());
    }

    #[test]
    fn lets_go_for_each_reason_alone() {
        let reasons = [
            Grip {
                holder_alive: false,
                ..HELD
            },
            Grip {
                gun_in_hand: false,
                ..HELD
            },
            Grip {
                ridden: true,
                ..HELD
            },
            Grip {
                dead_player: true,
                ..HELD
            },
        ];
        for grip in reasons {
            assert!(!grip.holds(), "{grip:?}");
        }
    }

    #[test]
    fn an_enderman_gets_away_past_six_blocks() {
        let off = |off| Grip {
            enderman_off: Some(off),
            ..HELD
        };
        assert!(off(3.6).holds());
        assert!(off(6.0).holds());
        assert!(!off(6.01).holds());
    }

    #[test]
    fn distance_is_straight() {
        assert_eq!(distance([1.0, 2.0, 3.0], [1.0, 5.0, 7.0]), 5.0);
    }
}
