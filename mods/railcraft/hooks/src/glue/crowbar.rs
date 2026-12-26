//! The crowbar on a cart (`CrowbarHandler#onEntityInteract`, `ItemCrowbar`): sneaking links two
//! carts, a plain click boosts one. Server side, main hand only; the click is always taken, so no
//! chest opens and nobody sits in the cart.

use super::{carts, id, locomotive};
use mod_api::*;
use rekkit_hooks::Game;
use std::sync::{Mutex, PoisonError};

/// `LinkageManager#getLinkageDistanceSq`: each end of a plain cart reaches 1.25 blocks.
const REACH: f64 = 1.25;
/// `ItemCrowbar#onLink`, `#onBoost`: durability per use.
const LINK_WEAR: i32 = 1;
const BOOST_WEAR: i32 = 3;
/// `CrowbarHandler#onEntityInteract`: the push a boost adds on each axis, away from the player.
const BOOST: f64 = 0.07;

/// Each player's first click: the cart they picked for a link (`CrowbarHandler.linkMap`). Kept until
/// their next click, and forgotten when the server stops.
static STARTED: Mutex<Vec<(u128, u128)>> = Mutex::new(Vec::new());

pub fn stopped() {
    STARTED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
}

pub fn interact(
    host: &mut dyn ServerHost,
    event: &EntityInteractEvent<'_>,
) -> Option<InteractionResult> {
    if event.hand != Hand::Main || !event.kind.ends_with("minecart") {
        return None;
    }
    let cart = host.entity(event.entity as u32)?;
    let player = host.acting_player()?.uuid();
    let mut game = Game::new(host)?.with_player(player, event.stack);
    if game.held()?.item != id("crowbar") {
        return None;
    }
    if game.is_sneaking() {
        link(&mut game, player, cart);
    } else {
        boost(&mut game, player, cart);
    }
    Some(InteractionResult::Success)
}

/// Takes the player's remembered cart out of `STARTED`.
fn take_started(player: u128) -> Option<u128> {
    let mut started = STARTED.lock().unwrap_or_else(PoisonError::into_inner);
    let at = started.iter().position(|(who, _)| *who == player)?;
    Some(started.remove(at).1)
}

/// `CrowbarHandler#onEntityInteract` with sneaking: the first cart is remembered, the second links
/// to it, or breaks the link if they were linked. A failed attempt forgets the first cart too.
fn link(game: &mut Game, player: u128, cart: EntityRef) {
    let Some(own) = cart.uuid(&mut *game.host) else {
        return;
    };
    let last =
        take_started(player).and_then(|id| game.level.entity_by_uuid(&*game.host, EntityUuid(id)));
    let Some(last) = last else {
        STARTED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((player, own));
        game.native_chat("Link Started");
        return;
    };
    let Some(other) = last.uuid(&mut *game.host) else {
        return;
    };
    let used = if carts::data(game.host, cart).links.has(other) {
        carts::change(game.host, cart, |c| c.links.remove(other));
        carts::change(game.host, last, |c| c.links.remove(own));
        game.native_chat("Link Broken");
        true
    } else if within_reach(game, cart, last) && carts::link(game.host, cart, last) {
        game.native_chat("Link Created");
        true
    } else {
        game.native_chat("Link Failed");
        false
    };
    if used {
        wear(game, LINK_WEAR);
    }
}

/// `LinkageManager#canLinkCarts`: the two carts' reach added up, squared against their distance.
fn within_reach(game: &Game, one: EntityRef, two: EntityRef) -> bool {
    let (Some(a), Some(b)) = (one.position(&*game.host), two.position(&*game.host)) else {
        return false;
    };
    let reach = 2.0 * REACH;
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    dx * dx + dy * dy + dz * dz <= reach * reach
}

/// `CrowbarHandler#onEntityInteract` without sneaking: the cart is pushed away from the player on
/// each axis; the crowbar takes 3 durability.
fn boost(game: &mut Game, player: u128, cart: EntityRef) {
    // `IDirectionalCart`: a locomotive reverses instead (`ItemCrowbar#onBoost`).
    if locomotive::is_locomotive(game.host, cart) {
        locomotive::reverse(game, cart);
        wear(game, BOOST_WEAR);
        return;
    }
    let me = game
        .level
        .entity_by_uuid(&*game.host, EntityUuid(player))
        .and_then(|e| e.position(&*game.host));
    let (Some(me), Some(at), Some([x, up, z])) =
        (me, cart.position(&*game.host), cart.velocity(&*game.host))
    else {
        return;
    };
    let push = |v: f64, cart_at: f64, player_at: f64| {
        if cart_at < player_at {
            v - BOOST
        } else {
            v + BOOST
        }
    };
    let velocity = [push(x, at[0], me[0]), up, push(z, at[2], me[2])];
    let _ = cart.set_velocity(game.host, velocity);
    wear(game, BOOST_WEAR);
}

/// One use of the crowbar. Creative keeps its durability.
fn wear(game: &mut Game, amount: i32) {
    if !game.is_creative() {
        game.damage_held(amount);
    }
}
