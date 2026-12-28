//! What is held when its holder changes level or leaves, and when the server stops.

use crate::flying_block::{is_flying_block, move_to_level};
use crate::held::{self, holding, move_to_hold_point};
use crate::hold::{find, let_go, lose};
use gravity::rules::hold_point;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// How long a pair may be apart, in ticks.
const PATIENCE: u32 = 100;

/// A holder on the way to another level.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trip {
    ticks_left: u32,
    /// The holder is there and the thing was sent after them.
    arrived: bool,
}

/// The pairs set aside, by the holder's UUID: they are not let go for being apart.
#[derive(Default)]
struct Trips(HashMap<u128, Trip>);

impl Trips {
    fn start(&mut self, holder: u128, arrived: bool) {
        let trip = Trip {
            ticks_left: PATIENCE,
            arrived,
        };
        self.0.insert(holder, trip);
    }

    /// One tick of `holder`'s pair, `together` when it could be held. Whether it stays a pair.
    fn stays(&mut self, holder: u128, together: bool) -> bool {
        let Some(trip) = self.0.get_mut(&holder) else {
            return together;
        };
        trip.ticks_left -= 1;
        // Together before the arrival, the holder has only not left yet.
        if trip.ticks_left == 0 || (together && trip.arrived) {
            self.0.remove(&holder);
            return together;
        }
        true
    }
}

/// As for `holding`: not to be kept locked across a call into the game.
fn trips() -> MutexGuard<'static, Trips> {
    static TRIPS: OnceLock<Mutex<Trips>> = OnceLock::new();
    TRIPS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Whether `holder` keeps what they hold after a tick in which it could be held, or not.
pub fn stays_held(holder: u128, together: bool) -> bool {
    trips().stays(holder, together)
}

pub fn entity_travel_to_dimension(
    host: &mut dyn ServerHost,
    event: &mut EntityTravelToDimensionEvent<'_>,
) -> Flow {
    let traveller = event.entity;
    // Only a player's arrival is told, so only they take something along.
    let is_player = host
        .living(traveller)
        .and_then(|living| living.player(&*host))
        .is_some();
    if event.cancelled || !is_player || stays_in_level(&*host, traveller, event.dimension) {
        return Flow::Continue;
    }
    if let Some(holder) = traveller.uuid(host)
        && holding().held_by(holder).is_some()
    {
        trips().start(holder, false);
    }
    Flow::Continue
}

/// An End gateway leads to the level it is in.
fn stays_in_level(host: &dyn ServerHost, entity: EntityRef, dimension: &str) -> bool {
    entity
        .level(host)
        .and_then(|level| level.dimension().id(host))
        .is_some_and(|id| *id == *dimension)
}

pub fn player_changed_dimension(
    host: &mut dyn ServerHost,
    event: &mut PlayerChangedDimensionEvent<'_>,
) {
    let holder = event.player;
    trips().0.remove(&holder);
    let thing = holding().held_by(holder);
    let Some(thing) = thing else {
        return;
    };
    if bring(host, holder, thing).is_some() {
        return;
    }
    match find(&*host, holder) {
        Some((_, player)) => lose(host, player),
        None => {
            let_go(host, holder);
        }
    }
}

/// Brings `thing` to the hold point of `holder`, who has just arrived, and holds it there.
/// None when it cannot come: then it is where it was.
fn bring(host: &mut dyn ServerHost, holder: u128, thing: u128) -> Option<()> {
    let (there, player) = find(&*host, holder)?;
    let (here, entity) = find(&*host, thing)?;
    if here.dimension() == there.dimension() {
        move_to_hold_point(host, player, entity);
        return Some(());
    }
    let [yaw, pitch] = player.rotation(&*host)?;
    let point = hold_point(player.eye_position(&*host)?, yaw.into(), pitch.into());
    // The holder's surroundings may still be loading, and nothing can be put there till then.
    let chunk = [point[0], point[2]].map(|c| (c.floor() as i32).div_euclid(16));
    if !there.load_chunk(host, chunk) {
        return None;
    }
    entity.reset_fall_distance(host);
    if is_flying_block(&*host, entity) {
        let moved = move_to_level(host, entity, there, point)?;
        let thing = moved.uuid(host)?;
        holding().set_held(holder, Some(thing));
        return Some(());
    }
    let dimension = there.dimension().id(&*host)?;
    if !entity.teleport_to_level(host, &dimension, point, None) {
        return None;
    }
    // A held player only gets there after this tick.
    if there.entity_by_uuid(&*host, EntityUuid(thing)).is_none() {
        trips().start(holder, true);
    }
    Some(())
}

pub fn player_logged_out(host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
    let player = event.player;
    trips().0.remove(&player);
    holding().pulling.remove(&player);
    let_go(host, player);
}

/// Nothing is held after a restart. A block saved in flight comes down by itself.
pub fn server_stopping() {
    *trips() = Trips::default();
    held::server_stopped();
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANN: u128 = 1;

    #[test]
    fn without_a_trip_a_pair_ends_at_once() {
        let mut trips = Trips::default();
        assert!(trips.stays(ANN, true));
        assert!(!trips.stays(ANN, false));
    }

    #[test]
    fn a_pair_apart_waits_100_ticks_at_most() {
        let mut trips = Trips::default();
        trips.start(ANN, false);
        assert!((1..PATIENCE).all(|_| trips.stays(ANN, false)));
        assert!(!trips.stays(ANN, false));
        assert!(trips.0.is_empty());
    }

    #[test]
    fn a_tick_before_leaving_does_not_end_the_trip() {
        let mut trips = Trips::default();
        trips.start(ANN, false);
        assert!(trips.stays(ANN, true));
        assert!(trips.stays(ANN, false));
    }

    #[test]
    fn a_trip_ends_when_both_have_arrived() {
        let mut trips = Trips::default();
        trips.start(ANN, true);
        assert!(trips.stays(ANN, false));
        assert!(trips.stays(ANN, true));
        assert!(!trips.stays(ANN, false));
    }
}
