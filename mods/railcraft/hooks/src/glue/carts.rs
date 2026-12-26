//! What the mod remembers of a cart, and what it does to carts each tick: links, launches, riders kept off.

use mod_api::*;
use rail::train::{self, Links};
use rekkit_hooks::machine;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

/// The air slows a launched cart less than the game's.
const LAUNCH_DRAG: f64 = 0.99999;
const GRAVITY: f64 = 0.04;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cart {
    pub links: Links,
    pub high_speed: bool,
    /// Ticks nothing may ride it.
    pub no_boarding: u32,
    /// Its speed in the air after a launching track.
    pub launched: Option<[f64; 3]>,
    /// Ticks its other half has been in another world.
    pub apart: u16,
}

/// Where each cart went last over the ground: a rail that chooses a way for a cart cannot look at it.
static HEADINGS: Mutex<Option<HashMap<u32, [f64; 2]>>> = Mutex::new(None);
const MOST_HEADINGS: usize = 4096;

pub fn heading(cart: EntityRef) -> Option<[f64; 2]> {
    let known = HEADINGS.lock().unwrap_or_else(PoisonError::into_inner);
    known.as_ref()?.get(&cart.id()).copied()
}

pub fn stopped() {
    *HEADINGS.lock().unwrap_or_else(PoisonError::into_inner) = None;
}

/// Before a cart moves.
pub fn before(host: &dyn Host, cart: EntityRef) {
    let Some([x, _, z]) = cart.velocity(host).filter(|v| v[0].hypot(v[2]) > 1.0e-3) else {
        return;
    };
    let mut known = HEADINGS.lock().unwrap_or_else(PoisonError::into_inner);
    let known = known.get_or_insert_default();
    if known.len() >= MOST_HEADINGS && !known.contains_key(&cart.id()) {
        known.clear();
    }
    known.insert(cart.id(), [x, z]);
}

static CART: AttachmentType<Cart> = AttachmentType {
    namespace: "railcraft",
    name: "cart",
    default: Cart::default,
    codec: Some(AttachmentCodec {
        encode: |cart| {
            let mut nbt = Compound::default();
            machine::store(&mut nbt, cart);
            Ok(nbt)
        },
        decode: |nbt| machine::load(nbt).ok_or(AttachmentError::Decode),
    }),
    copy_on_death: false,
    sync: false,
};

pub fn data(host: &mut dyn ServerHost, cart: EntityRef) -> Cart {
    let found = CART.get_existing(host, Holder::Entity(cart.id()));
    found.ok().flatten().unwrap_or_default()
}

/// Changes what is remembered of a cart; nothing is written if it stays the same.
pub fn change<R>(host: &mut dyn ServerHost, cart: EntityRef, f: impl FnOnce(&mut Cart) -> R) -> R {
    let before = data(host, cart);
    let mut after = before.clone();
    let out = f(&mut after);
    if after != before {
        let holder = Holder::Entity(cart.id());
        let kept = if after == Cart::default() {
            CART.remove(host, holder).map(|_| ())
        } else {
            CART.set(host, holder, after).map(|_| ())
        };
        if let Err(error) = kept {
            log::error!("a cart's data was not saved: {error:?}");
        }
    }
    out
}

/// Links two carts, if both have a free end.
pub fn link(host: &mut dyn ServerHost, one: EntityRef, two: EntityRef) -> bool {
    let (Some(a), Some(b)) = (one.uuid(host), two.uuid(host)) else {
        return false;
    };
    let (mut first, mut second) = (data(host, one).links, data(host, two).links);
    if a == b || first.has(b) || !first.add(b) || !second.add(a) {
        return false;
    }
    change(host, one, |cart| cart.links = first);
    change(host, two, |cart| cart.links = second);
    true
}

/// Takes a cart out of its train.
pub fn unlink(host: &mut dyn ServerHost, cart: EntityRef) {
    let own = cart.uuid(host);
    let links = change(host, cart, |cart| std::mem::take(&mut cart.links));
    for other in links.0.into_iter().flatten() {
        if let (Some(own), Some(other)) = (own, host.entity_by_uuid(EntityUuid(other))) {
            change(host, other, |cart| cart.links.remove(own));
        }
    }
}

struct Seen {
    entity: EntityRef,
    data: Cart,
    body: train::Cart,
    up: f64,
}

/// Every loaded cart of this world that has something remembered.
fn seen(host: &mut dyn ServerHost) -> HashMap<u128, Seen> {
    let rows: Vec<(EntityRef, Cart)> = match host.query(&CART) {
        Ok(batch) => batch
            .iter()
            .filter_map(|row| {
                let row = row.ok()?;
                match row.holder {
                    AttachmentHolder::Entity(entity) => Some((entity, row.value.clone())),
                    _ => None,
                }
            })
            .collect(),
        Err(_) => return HashMap::new(),
    };
    let mut all = HashMap::new();
    for (entity, data) in rows {
        let place = (
            entity.position(&*host),
            entity.velocity(&*host),
            entity.uuid(host),
        );
        if let (Some(pos), Some([x, up, z]), Some(uuid)) = place {
            let body = train::Cart {
                pos,
                speed: [x, z],
                moves: data.launched.is_none(),
            };
            let one = Seen {
                entity,
                data,
                body,
                up,
            };
            all.insert(uuid, one);
        }
    }
    all
}

pub fn tick(host: &mut dyn ServerHost) {
    let mut all = seen(host);
    let mut names: Vec<u128> = all.keys().copied().collect();
    names.sort_unstable();
    for name in &names {
        let one = &all[name];
        let (entity, data) = (one.entity, one.data.clone());
        if data.no_boarding > 0 {
            entity.eject_passengers(host);
            change(host, entity, |cart| cart.no_boarding -= 1);
        }
        if let Some([x, y, z]) = data.launched {
            fly(host, entity, [x, y, z]);
            continue;
        }
        for other in data.links.0.into_iter().flatten() {
            pull(host, &mut all, *name, other);
        }
    }
    for one in all.values().filter(|one| !one.data.links.is_empty()) {
        // A held cart, or one that is thrown, does not take part.
        if one.body.moves {
            let [x, z] = one.body.speed.map(|speed| speed * train::DRAG);
            let _ = one.entity.set_velocity(host, [x, one.up, z]);
        }
    }
}

fn pull(host: &mut dyn ServerHost, all: &mut HashMap<u128, Seen>, name: u128, other: u128) {
    let entity = all[&name].entity;
    let Some(two) = all.get(&other) else {
        // Not loaded, gone, or in another world.
        let apart = change(host, entity, |cart| {
            cart.apart = cart.apart.saturating_add(1);
            cart.apart
        });
        if apart > train::APART_TICKS {
            change(host, entity, |cart| {
                cart.links.remove(other);
                cart.apart = 0;
            });
        }
        return;
    };
    let (mut a, mut b) = (all[&name].body, two.body);
    let (high_speed, mate) = (all[&name].data.high_speed, two.entity);
    let mutual = two.data.links.has(name);
    if all[&name].data.apart > 0 {
        change(host, entity, |cart| cart.apart = 0);
    }
    if mutual && train::pull(&mut a, &mut b, high_speed) {
        for (name, body) in [(name, a), (other, b)] {
            if let Some(one) = all.get_mut(&name) {
                one.body = body;
            }
        }
    } else {
        change(host, entity, |cart| cart.links.remove(other));
        change(host, mate, |cart| cart.links.remove(name));
    }
}

/// `TrackLauncher`: the cart keeps its speed in the air until it lands.
fn fly(host: &mut dyn ServerHost, cart: EntityRef, [x, y, z]: [f64; 3]) {
    let rails = host
        .minecart(cart)
        .and_then(|cart| cart.is_on_rails(&*host));
    if y < 0.0 && (cart.on_ground(&*host) == Some(true) || rails == Some(true)) {
        change(host, cart, |cart| cart.launched = None);
        return;
    }
    let speed = [
        x * LAUNCH_DRAG,
        (y - GRAVITY) * LAUNCH_DRAG,
        z * LAUNCH_DRAG,
    ];
    let _ = cart.set_velocity(host, speed);
    change(host, cart, |cart| cart.launched = Some(speed));
}
