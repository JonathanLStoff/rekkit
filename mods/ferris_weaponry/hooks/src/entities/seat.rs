use ferris_weaponry::V3;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

const STAND: &str = "minecraft:armor_stand";
const TAG: &str = "balkons_weaponmod_seat";
const BEHIND: f64 = 0.85;
const HALF_RIDER: f64 = 0.3;
const RIDER_HEIGHT: f64 = 1.8;
const UP: f64 = 0.15;
const RIDER_BELOW_STAND: f64 = 0.6;
const EYE: f64 = UP + 1.62;
const CANNON_TOP: f64 = 1.0;
const JUMP_KEY: i32 = 16;

#[derive(Debug, Clone, Copy)]
struct Seat {
    cannon: EntityRef,
    stand: EntityRef,
    rider: EntityRef,
    player: u128,
    held: bool,
    tapped: bool,
}

static SEATS: Mutex<Vec<Seat>> = Mutex::new(Vec::new());

fn seats() -> MutexGuard<'static, Vec<Seat>> {
    SEATS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn seat_of(cannon: EntityRef) -> Option<Seat> {
    seats().iter().find(|seat| seat.cannon == cannon).copied()
}

fn is_taken(host: &dyn ServerHost, seat: &Seat) -> bool {
    seat.stand
        .passengers(host)
        .is_some_and(|all| all.contains(&seat.rider))
}

pub fn rider(host: &dyn ServerHost, cannon: EntityRef) -> Option<EntityRef> {
    let seat = seat_of(cannon)?;
    is_taken(host, &seat).then_some(seat.rider)
}

pub fn ridden_by(rider: EntityRef) -> Option<EntityRef> {
    let seats = seats();
    let seat = seats.iter().find(|seat| seat.rider == rider)?;
    Some(seat.cannon)
}

pub fn sit(host: &mut dyn ServerHost, cannon: EntityRef, player: PlayerRef) -> bool {
    if rider(host, cannon).is_some() {
        return false;
    }
    throw_off(host, cannon);
    let rider = player.entity();
    let (Some(level), Some([yaw, pitch])) = (cannon.level(host), rider.rotation(host)) else {
        return false;
    };
    super::cannon::face(host, cannon, yaw, pitch);
    let Some(at) = place(host, cannon) else {
        return false;
    };
    let mut saved = Compound::new();
    for flag in ["NoGravity", "Invisible", "Invulnerable", "Marker"] {
        saved.insert(flag.into(), Tag::Byte(1));
    }
    let dimension = level.dimension_id().to_string();
    let stand = host.summon(&dimension, STAND, at, saved);
    let Some(stand) = stand.and_then(|id| host.entity(id)) else {
        return false;
    };
    let seat = Seat {
        cannon,
        stand,
        rider,
        player: player.uuid(),
        held: false,
        tapped: false,
    };
    seats().push(seat);
    if stand.add_tag(host, TAG) && rider.start_riding(host, stand, true) {
        return true;
    }
    seats().retain(|other| other.stand != stand);
    stand.discard(host);
    false
}

pub fn throw_off(host: &mut dyn ServerHost, cannon: EntityRef) {
    let Some(seat) = seat_of(cannon) else {
        return;
    };
    seats().retain(|other| other.stand != seat.stand);
    if is_taken(host, &seat) {
        seat.rider.stop_riding(host);
    }
    let_out(host, &seat);
    seat.stand.discard(host);
}

pub fn follow(host: &mut dyn ServerHost, cannon: EntityRef) {
    let Some(seat) = seat_of(cannon) else {
        return;
    };
    if !is_taken(host, &seat) {
        throw_off(host, cannon);
        return;
    }
    let (Some(at), Some(was)) = (place(host, cannon), seat.stand.position(host)) else {
        return;
    };
    if (0..3).any(|i| (at[i] - was[i]).abs() > 1.0e-3) {
        seat.stand.teleport_to(host, at, None);
    }
}

pub fn jumps(host: &dyn ServerHost, cannon: EntityRef) -> bool {
    let mut seats = seats();
    let Some(seat) = seats.iter_mut().find(|seat| seat.cannon == cannon) else {
        return false;
    };
    let pressed = seat.held || std::mem::take(&mut seat.tapped);
    let rider = seat.rider;
    drop(seats);
    pressed
        || host
            .living(rider)
            .and_then(|living| living.is_jumping(host))
            .unwrap_or(false)
}

pub fn player_input(player: u128, flags: i32) {
    let held = flags & JUMP_KEY != 0;
    for seat in seats().iter_mut().filter(|seat| seat.player == player) {
        seat.tapped |= held && !seat.held;
        seat.held = held;
    }
}

pub fn joined(host: &dyn ServerHost, event: &EntityJoinLevelEvent<'_>) -> Flow {
    if event.kind != STAND {
        return Flow::Continue;
    }
    let left_over = host.entity(event.entity).is_some_and(|stand| {
        let tagged = stand
            .tags(host)
            .is_some_and(|tags| tags.iter().any(|tag| tag == TAG));
        tagged && !seats().iter().any(|seat| seat.stand == stand)
    });
    if left_over {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

pub fn left(host: &mut dyn ServerHost, event: &EntityLeaveLevelEvent<'_>) {
    if event.kind != super::cannon::CANNON {
        return;
    }
    let cannon = seats()
        .iter()
        .find(|seat| seat.cannon.id() == event.entity)
        .map(|seat| seat.cannon);
    if let Some(cannon) = cannon {
        throw_off(host, cannon);
    }
}

pub fn server_stopped() {
    seats().clear();
}

fn place(host: &dyn ServerHost, cannon: EntityRef) -> Option<V3> {
    let level = cannon.level(host)?;
    let [x, y, z] = cannon.position(host)?;
    let (sin, cos) = f64::from(cannon.rotation(host)?[0]).to_radians().sin_cos();
    let reach = BEHIND + HALF_RIDER;
    let head = [x, y + EYE, z];
    let back = [x - sin * reach, y + EYE, z + cos * reach];
    let wall = level
        .clip(host, head, back, ClipBlock::Collider, ClipFluid::None)
        .filter(|hit| !hit.miss);
    let behind = wall.map_or(BEHIND, |hit| {
        let [hx, _, hz] = hit.location;
        ((hx - x).hypot(hz - z) - HALF_RIDER).clamp(0.0, BEHIND)
    });
    Some([
        x - sin * behind,
        y + UP + RIDER_BELOW_STAND,
        z + cos * behind,
    ])
}

fn let_out(host: &mut dyn ServerHost, seat: &Seat) {
    let rider = seat.rider;
    if rider.is_alive(host) != Some(true) || rider.is_passenger(host) != Some(false) {
        return;
    }
    let (Some(level), Some([x, y, z])) = (seat.cannon.level(host), seat.cannon.position(host))
    else {
        return;
    };
    let (Some(at), Some(sat)) = (rider.position(host), seat.stand.position(host)) else {
        return;
    };
    let still_there = rider.level(host) == Some(level)
        && (at[0] - sat[0]).hypot(at[2] - sat[2]) < 0.5
        && (at[1] - sat[1]).abs() < 1.5;
    if !still_there {
        return;
    }
    let top = y + CANNON_TOP;
    let low = [x, top + 0.01, z];
    let high = [x, top + RIDER_HEIGHT, z];
    let blocked = level
        .clip(host, low, high, ClipBlock::Collider, ClipFluid::None)
        .is_some_and(|hit| !hit.miss);
    let foot = if blocked { y } else { top };
    rider.teleport_to(host, [x, foot, z], None);
}
