//! Linked carts: how a link pulls, when it breaks, and which carts make a train.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

/// How near two carts must be to be linked, for each of the two.
pub const REACH: f64 = 1.25;
/// The rest length of a link, for each of the two.
pub const REST: f64 = 0.78;
pub const BREAKS: f64 = 8.0;
/// Ticks two linked carts may be in different worlds.
pub const APART_TICKS: u16 = 200;
/// What a linked cart keeps of its speed each tick.
pub const DRAG: f64 = 0.9;
const STIFFNESS: f64 = 0.7;
const LIMIT: f64 = 6.0;

pub type Flat = [f64; 2];

/// The two carts a cart is linked to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Links(pub [Option<u128>; 2]);

impl Links {
    pub fn has(&self, other: u128) -> bool {
        self.0.contains(&Some(other))
    }

    pub fn is_empty(&self) -> bool {
        self.0 == [None, None]
    }

    /// False when both ends are taken.
    pub fn add(&mut self, other: u128) -> bool {
        let Some(free) = self.0.iter_mut().find(|end| end.is_none()) else {
            return false;
        };
        *free = Some(other);
        true
    }

    pub fn remove(&mut self, other: u128) {
        for end in &mut self.0 {
            if *end == Some(other) {
                *end = None;
            }
        }
    }
}

/// One cart of a link.
#[derive(Clone, Copy, Debug)]
pub struct Cart {
    pub pos: [f64; 3],
    /// Its speed over the ground.
    pub speed: Flat,
    /// False for one that is held by a track.
    pub moves: bool,
}

/// `LinkageHandler#adjustVelocity`: pulls two linked carts together. Each of the two does this once a
/// tick, so a link pulls twice. False breaks the link.
pub fn pull(one: &mut Cart, two: &mut Cart, high_speed: bool) -> bool {
    let gap: [f64; 3] = [0, 1, 2].map(|i| two.pos[i] - one.pos[i]);
    let far = gap.iter().map(|v| v * v).sum::<f64>().sqrt();
    if far > BREAKS {
        return false;
    }
    let flat = gap[0].hypot(gap[2]);
    if flat < 1.0e-6 {
        return true;
    }
    let unit = [gap[0] / flat, gap[2] / flat];
    let push = |force: f64, one: &mut Cart, two: &mut Cart| {
        for (i, part) in unit.iter().enumerate() {
            let part = (force * part).clamp(-LIMIT, LIMIT);
            if one.moves {
                one.speed[i] += part;
            }
            if two.moves {
                two.speed[i] -= part;
            }
        }
    };
    push(STIFFNESS * (far - 2.0 * REST), one, two);
    let apart = (0..2).map(|i| (two.speed[i] - one.speed[i]) * unit[i]);
    let damping = if high_speed { 0.3 } else { 0.4 };
    push(damping * apart.sum::<f64>(), one, two);
    true
}

/// Every cart linked to `start`, itself first, near ones before far ones.
pub fn train(links: &HashMap<u128, Links>, start: u128) -> Vec<u128> {
    let mut seen = HashSet::from([start]);
    let mut next = VecDeque::from([start]);
    let mut all = Vec::new();
    while let Some(cart) = next.pop_front() {
        all.push(cart);
        let ends = links.get(&cart).copied().unwrap_or_default().0;
        next.extend(ends.into_iter().flatten().filter(|end| seen.insert(*end)));
    }
    all
}
