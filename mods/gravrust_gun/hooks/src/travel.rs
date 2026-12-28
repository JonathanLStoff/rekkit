//! What is held when its holder changes level or leaves, and when the server stops.
//!
//! The holder goes first. The thing is sent after them from the tick of the level it is still
//! in, for the engine moves an entity only while its level is the one in place: when it tells
//! that the holder has arrived, the old level no longer is.

use crate::flying_block::{feet_below, is_flying_block};
use crate::gun::is_player;
use crate::held::{self, holding};
use crate::hold::{is_dead_player, let_go, lose};
use gravity::rules::hold_point;
use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

/// How long each part of a trip may take, in ticks.
const PATIENCE: u32 = 100;

/// Keeps the level that is left ticking, and the thing's chunk loaded, until the thing is out.
static TICKETS: OnceLock<TicketController> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// The holder is about to leave, or not there yet.
    Leaving,
    /// The holder is there: the thing is to be sent.
    Arrived,
    /// A held player was sent. They only get there after the tick.
    Sent,
}

#[derive(Clone, Copy, Debug)]
struct Trip {
    stage: Stage,
    ticks_left: u32,
    /// The chunk held loaded.
    chunk: Option<ChunkRef>,
}

/// The holders on the way to another level, by UUID.
#[derive(Default)]
struct Trips(HashMap<u128, Trip>);

impl Trips {
    /// Puts `holder`'s trip at `stage`, a new one if there is none. A chunk held stays held.
    fn reach(&mut self, holder: u128, stage: Stage) -> &mut Trip {
        let chunk = self.0.get(&holder).and_then(|trip| trip.chunk);
        let trip = Trip {
            stage,
            ticks_left: PATIENCE,
            chunk,
        };
        let slot = self.0.entry(holder).or_insert(trip);
        *slot = trip;
        slot
    }

    fn stage(&self, holder: u128) -> Option<Stage> {
        self.0.get(&holder).map(|trip| trip.stage)
    }

    /// One tick: whose trip has taken too long. An arrival that is not told counts as one.
    fn tick(&mut self) -> Vec<u128> {
        let mut late = Vec::new();
        for (&holder, trip) in &mut self.0 {
            trip.ticks_left = trip.ticks_left.saturating_sub(1);
            if trip.ticks_left > 0 {
                continue;
            }
            if trip.stage == Stage::Leaving {
                trip.stage = Stage::Arrived;
                trip.ticks_left = PATIENCE;
            } else {
                late.push(holder);
            }
        }
        late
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

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = TICKETS.set(r.register_ticket_controller("gravrust_gun:travel", false));
}

pub fn on_the_way(holder: u128) -> bool {
    trips().stage(holder).is_some()
}

/// Ends `holder`'s trip, if they are on one, and lets the chunk go.
fn end(host: &mut dyn ServerHost, holder: u128) {
    let trip = trips().0.remove(&holder);
    if let Some(chunk) = trip.and_then(|trip| trip.chunk) {
        hold_chunk(host, chunk, holder, false);
    }
}

fn hold_chunk(host: &mut dyn ServerHost, chunk: ChunkRef, holder: u128, held: bool) -> bool {
    TICKETS
        .get()
        .is_some_and(|&tickets| chunk.set_transient_forced(host, tickets, holder, held, false))
}

pub fn entity_travel_to_dimension(
    host: &mut dyn ServerHost,
    event: &mut EntityTravelToDimensionEvent<'_>,
) -> Flow {
    let traveller = event.entity;
    // Only players take something along.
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
        log::debug!("{holder:x} leaves for {}", event.dimension);
        let holds_chunk = trips().reach(holder, Stage::Leaving).chunk.is_some();
        if !holds_chunk {
            stay_behind(host, holder, traveller);
        }
    }
    Flow::Continue
}

/// Holds the chunk `player` is in; what they hold is in it or next to it, so loaded too.
fn stay_behind(host: &mut dyn ServerHost, holder: u128, player: EntityRef) -> Option<()> {
    let level = player.level(&*host)?;
    let chunk = host.chunk(level, chunk_of(player.position(&*host)?))?;
    if hold_chunk(host, chunk, holder, true) {
        trips().reach(holder, Stage::Leaving).chunk = Some(chunk);
    } else {
        log::debug!("the chunk {holder:x} leaves is not held loaded");
    }
    Some(())
}

fn chunk_of([x, _, z]: [f64; 3]) -> [i32; 2] {
    [x, z].map(|c| (c.floor() as i32).div_euclid(16))
}

/// An End gateway leads to the level it is in.
fn stays_in_level(host: &dyn ServerHost, entity: EntityRef, dimension: &str) -> bool {
    entity
        .level(host)
        .and_then(|level| level.dimension().id(host))
        .is_some_and(|id| *id == *dimension)
}

/// Only takes note: the level left is not in place now, and what is in it out of reach.
pub fn player_changed_dimension(event: &PlayerChangedDimensionEvent<'_>) {
    let holder = event.player;
    let holds = holding().held_by(holder).is_some();
    if holds {
        log::debug!("{holder:x} has arrived: what they hold is sent after them");
        trips().reach(holder, Stage::Arrived);
    }
}

/// The holder and what they hold are in the same level.
pub fn together(host: &mut dyn ServerHost, holder: u128) {
    let stage = trips().stage(holder);
    // Before the arrival, the holder has only not left yet.
    if matches!(stage, Some(Stage::Arrived | Stage::Sent)) {
        log::debug!("{holder:x} and what they hold are in the same level again");
        end(host, holder);
    }
}

/// `entity`, in the level in place, is held by a player who is in another one: it is sent after
/// them once they have arrived, or let go here when it cannot follow.
pub fn follow(
    host: &mut dyn ServerHost,
    (holder, player, there): (u128, EntityRef, LevelRef),
    (entity, here): (EntityRef, LevelRef),
) {
    if is_dead_player(&*host, entity) || is_dead_player(&*host, player) {
        log::debug!("what {holder:x} holds is let go: one of the two died on the way");
        let_go(host, holder);
        return;
    }
    let stage = trips().stage(holder);
    // Without a trip nothing told of one, and nothing will.
    if matches!(stage, Some(Stage::Leaving | Stage::Sent)) {
        return;
    }
    if let Err(why) = send(host, player, there, entity) {
        log::debug!("what {holder:x} holds stays behind: {why}");
        lose(host, player);
        return;
    }
    // Its own statement: the lock must be free again before the game is asked anything.
    let thing = holding().held_by(holder);
    let still_here =
        thing.is_some_and(|thing| here.entity_by_uuid(&*host, EntityUuid(thing)).is_some());
    if !still_here {
        log::debug!("what {holder:x} holds was sent after them");
        // The next level tick that finds it with its holder ends the trip.
        trips().reach(holder, Stage::Arrived);
    } else if is_player(&*host, entity) {
        log::debug!("the player held by {holder:x} leaves after this tick");
        trips().reach(holder, Stage::Sent);
    } else {
        log::debug!("what {holder:x} holds stays behind: its travel was cancelled");
        lose(host, player);
    }
}

/// Sends `entity` to the hold point of `player` in the level `there`. On an error it is where it
/// was, as it was: the engine moves it whole, its UUID and all it carries, or not at all.
fn send(
    host: &mut dyn ServerHost,
    player: EntityRef,
    there: LevelRef,
    entity: EntityRef,
) -> Result<(), &'static str> {
    let (Some(eyes), Some([yaw, pitch])) = (player.eye_position(&*host), player.rotation(&*host))
    else {
        return Err("its holder has no place");
    };
    let mut point = hold_point(eyes, yaw.into(), pitch.into());
    if is_flying_block(&*host, entity) {
        point = feet_below(point);
    }
    // The holder's surroundings may still be loading, and nothing can be put there till then.
    if !there.load_chunk(host, chunk_of(point)) {
        return Err("the chunk it would come to does not load");
    }
    let Some(dimension) = there.dimension().id(&*host) else {
        return Err("the level it would come to has no name");
    };
    entity.reset_fall_distance(host);
    if entity.teleport_to_level(host, &dimension, point, None) {
        Ok(())
    } else {
        Err("the engine does not move it to another level")
    }
}

/// Once a server tick: ends the trips that lead nowhere.
pub fn tick(host: &mut dyn ServerHost) {
    let late = trips().tick();
    for holder in late {
        log::debug!("what {holder:x} holds is let go: it did not get to them in time");
        end(host, holder);
        let player = host.player(holder);
        match player {
            Some(player) => lose(host, player.entity()),
            None => {
                let_go(host, holder);
            }
        }
    }
    let on_the_way: Vec<u128> = trips().0.keys().copied().collect();
    for holder in on_the_way {
        let holds = holding().held_by(holder).is_some();
        if !holds {
            end(host, holder);
        }
    }
}

pub fn player_logged_out(host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
    let player = event.player;
    end(host, player);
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
    fn an_arrival_that_is_not_told_counts_after_100_ticks() {
        let mut trips = Trips::default();
        trips.reach(ANN, Stage::Leaving);
        for _ in 1..PATIENCE {
            assert!(trips.tick().is_empty());
        }
        assert_eq!(trips.stage(ANN), Some(Stage::Leaving));
        assert!(trips.tick().is_empty());
        assert_eq!(trips.stage(ANN), Some(Stage::Arrived));
    }

    #[test]
    fn what_was_sent_has_100_ticks_to_get_there() {
        for stage in [Stage::Arrived, Stage::Sent] {
            let mut trips = Trips::default();
            trips.reach(ANN, stage);
            assert!((1..PATIENCE).all(|_| trips.tick().is_empty()));
            assert_eq!(trips.tick(), [ANN]);
        }
    }

    #[test]
    fn each_stage_starts_the_wait_again() {
        let mut trips = Trips::default();
        trips.reach(ANN, Stage::Leaving);
        trips.tick();
        assert_eq!(trips.reach(ANN, Stage::Arrived).ticks_left, PATIENCE);
        assert_eq!(trips.stage(ANN), Some(Stage::Arrived));
    }

    #[test]
    fn chunks_go_down_below_zero() {
        assert_eq!(chunk_of([-0.5, 64.0, 16.0]), [-1, 1]);
        assert_eq!(chunk_of([15.9, 64.0, -16.0]), [0, -1]);
    }
}
