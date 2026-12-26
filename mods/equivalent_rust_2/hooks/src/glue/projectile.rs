//! The projectiles the rings, amulets, lenses and the stone throw: their flight. What each does in the air and
//! where it hits is in `impacts`.
//! Each shot is a vanilla snowball: a type of its own would need a client renderer. The impact hook cancels
//! vanilla's hit on a snowball that is one of ours.

use super::impacts::{self, Hit};
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::sync::{Mutex, MutexGuard};

/// What flies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    /// Evertide amulet.
    Water,
    /// Volcanite amulet.
    Lava,
    /// Swiftwolf's Rending Gale.
    Wind,
    /// Ring of ignition.
    Fire,
    /// Zero ring.
    Ice,
    /// Philosopher's stone, at this charge.
    Essence { charge: u8 },
    /// Hyperkinetic and catalytic lens: the size of its blast, and what it costs.
    Hyperkinesis { power: u8, cost: u8 },
}

/// A shot in the air: its level, its thrower, the straight line it keeps to and its age in ticks.
struct Flight {
    entity: EntityRef,
    level: LevelRef,
    owner: u128,
    shot: Shot,
    velocity: [f64; 3],
    age: u32,
}

static FLIGHTS: Mutex<Vec<Flight>> = Mutex::new(Vec::new());

fn flights() -> MutexGuard<'static, Vec<Flight>> {
    FLIGHTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn register(_r: &mut dyn Registrar) {}

/// The speed each shot is thrown at, as the original's calcVelo.
fn speed(shot: Shot) -> f32 {
    match shot {
        Shot::Fire => 1.999,
        Shot::Ice => 1.5,
        Shot::Lava => 0.991,
        Shot::Water | Shot::Wind | Shot::Essence { .. } | Shot::Hyperkinesis { .. } => 1.991,
    }
}

/// The ticks a shot may fly before it is removed.
fn lifetime(shot: Shot) -> u32 {
    match shot {
        Shot::Essence { .. } => 120,
        _ => 60,
    }
}

/// Throws `shot` from the player's eyes along their look.
pub fn launch(game: &mut Game, shot: Shot) {
    let Some(owner) = game.player() else {
        return;
    };
    let Some(thrower) = game.host.player(owner).map(|p| LivingRef::new(p.entity())) else {
        return;
    };
    let Ok(kind) = Identifier::parse("minecraft:snowball") else {
        return;
    };
    let snowball = rekkit_core::inventory::ItemStack::new("minecraft:snowball".to_string(), 1);
    let Some(stack) = game.engine(&bridge::engine_stack(&snowball)) else {
        return;
    };
    let thrown =
        game.host
            .spawn_projectile_from_rotation(thrower, &kind, &stack, 0.0, speed(shot), 0.0);
    let Some(entity) = thrown.map(|projectile| projectile.entity()) else {
        return;
    };
    // The zero ring throws the game's own snowball (`uq`), which flies and hits by itself.
    if shot == Shot::Ice {
        return;
    }
    let Some(velocity) = entity.velocity(&*game.host) else {
        return;
    };
    let level = game.level;
    flights().push(Flight {
        entity,
        level,
        owner,
        shot,
        velocity,
        age: 0,
    });
}

/// Once a tick of each level: its flights go on in their line. The list is not locked while a shot acts, so
/// that a shot may throw another.
pub fn tick(host: &mut dyn ServerHost, event: &mut LevelTickPostEvent) {
    let mine: Vec<Flight> = flights()
        .extract_if(.., |flight| flight.level == event.level)
        .collect();
    for mut flight in mine {
        let mut game = Game::at(&mut *host, event.level).with_player(flight.owner, None);
        if advance(&mut game, &mut flight) {
            flights().push(flight);
        }
    }
}

/// One tick of a flight; false when it is over.
fn advance(game: &mut Game, flight: &mut Flight) -> bool {
    let Some(at) = flight.entity.position(&*game.host) else {
        return false;
    };
    flight.age += 1;
    if flight.age > lifetime(flight.shot)
        || !impacts::fly(game, flight.shot, flight.entity, at, flight.velocity)
    {
        flight.entity.discard(&mut *game.host);
        return false;
    }
    flight.entity.set_velocity(&mut *game.host, flight.velocity);
    true
}

/// `projectile_impact`: one of our shots acts as itself, not as a snowball, and is gone.
pub fn impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    let Some(projectile) = host.entity(event.projectile) else {
        return;
    };
    let found = flights()
        .extract_if(.., |flight| flight.entity == projectile)
        .next();
    let Some(flight) = found else {
        return;
    };
    event.cancelled = true;
    let hit = Hit {
        entity: event.entity.and_then(|id| host.entity(id)),
        block: event.block,
        face: event.face,
        at: event.at,
        velocity: flight.velocity,
    };
    let mut game = Game::at(&mut *host, flight.level).with_player(flight.owner, None);
    impacts::hit(&mut game, flight.shot, &hit);
    flight.entity.discard(&mut *game.host);
}

/// Whether the engine must report impacts: only while a shot flies.
pub fn hears() -> bool {
    !flights().is_empty()
}

/// Drops every flight: a stopped server takes its entities with it.
pub fn stopped() {
    flights().clear();
}
