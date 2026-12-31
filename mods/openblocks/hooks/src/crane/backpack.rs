//! The crane on a player's back (`ItemCraneBackpack`): it has a magnet, and its arm may stop at
//! blocks.

use std::sync::{Mutex, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::crane::backpack::*;

use super::magnet;

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn is_worn(host: &dyn Host, body: EntityRef) -> bool {
    let worn = host
        .living(body)
        .and_then(|living| living.equipment(host, EquipmentSlot::Chest));
    worn.is_some_and(|stack| stack.item().id(host) == ITEM)
}

pub fn player_tick_post(host: HostSide, player: PlayerRef) {
    if let HostSide::Server(host) = host {
        magnet::player_tick(host, player);
    }
}

/// Where this window's player stood with a free arm. A client moves its player itself, so it is
/// the client that holds him.
static FREE: Mutex<Free> = Mutex::new(Free { last: None });

pub fn left_the_world() {
    *FREE.lock().unwrap_or_else(PoisonError::into_inner) = Free::default();
}

pub fn local_player_moved(host: &mut dyn ClientHost, player: PlayerRef) {
    if !settings().crane.do_crane_collision_check || back_from_a_wall(host, player).is_none() {
        left_the_world();
    }
}

/// None without a crane.
fn back_from_a_wall(host: &mut dyn ClientHost, player: PlayerRef) -> Option<()> {
    let worn = host.local_equipment(EquipmentSlot::Chest)?;
    if worn.item().id(&*host) != ITEM {
        return None;
    }
    let body = player.entity();
    let level = body.level(&*host)?;
    let [yaw, pitch] = host.local_rotation()?;
    let now = Stand {
        at: body.position(&*host)?,
        yaw,
    };
    let hits = |stand: &Stand| {
        let mut arm = stand.arm().into_iter();
        arm.any(|part| level.has_collisions(&*host, part) == Some(true))
    };
    let back = FREE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .check(now, hits);
    if let Some(back) = back {
        host.set_local_player_position(back.at);
        if let Err(error) = host.set_local_rotation(back.yaw, pitch) {
            log::debug!("the view does not go back: {error:?}");
        }
        host.set_local_player_velocity([0.0; 3]);
    }
    Some(())
}
