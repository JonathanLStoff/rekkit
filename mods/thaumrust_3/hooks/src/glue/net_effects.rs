//! Glue for the effects sent over the network: a block's sparkle and bubbles, a wisp's zap and a furnace's sparks.
//!
//! `block_sparkle`, `block_bubbles`, `wisp_zap` and `furnace_sparks` are for the server; `receive` is the client's side of them.

use super::client::{particle_block, particle_light, particles};
use super::net;
use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};
use tc::bellows::Facing;
use tc::infernal_furnace::SPARKS;
use tc::net::{EFFECT_RANGE, Message};

/// How many sparkles most callers of [`block_sparkle`] show, before the particle setting.
pub const SPARKLES: i8 = 5;
/// Each sparkle has a colour of its own.
const ANY_COLOUR: i8 = -1;
/// A zap ends this far below its target's eyes.
const BELOW_EYES: f64 = 0.7;
/// The most zaps that wait to be drawn; the oldest go first.
const MAX_ZAPS: usize = 32;

/// The zaps received and not yet drawn.
static ZAPS: Mutex<Vec<Zap>> = Mutex::new(Vec::new());

/// The two ends of a wisp's bolt, as they were when the message came.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zap {
    pub from: [f64; 3],
    pub to: [f64; 3],
}

// The server's side.

/// The block at `pos` sparkles for the players near `by`, who did it. `colour` 0 is a structure made with a wand,
/// 3 the trade wand, -1 any for each sparkle. `count` is before the particle setting.
pub fn block_sparkle(
    host: &mut dyn ServerHost,
    by: EntityRef,
    pos: [i32; 3],
    colour: i8,
    count: i8,
) {
    let at = pos;
    send(host, by, &Message::Sparkle { at, colour, count });
}

/// Bubbles in this colour (parts of 0 to 1) on the four sides of the block at `pos`, for the players near `by`,
/// who did it.
pub fn block_bubbles(host: &mut dyn ServerHost, by: EntityRef, pos: [i32; 3], rgb: [f32; 3]) {
    send(host, by, &Message::Bubbles { at: pos, rgb });
}

/// A bolt from the wisp `source` to `target`, for the players near the wisp.
pub fn wisp_zap(host: &mut dyn ServerHost, source: EntityRef, target: EntityRef) {
    let message = Message::WispZap {
        source: source.id().cast_signed(),
        target: target.id().cast_signed(),
    };
    send(host, source, &message);
}

/// Sparks out of the front of the infernal furnace with its heart at `pos`, for the players near it.
pub fn furnace_sparks(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], front: Facing) {
    let message = Message::FurnaceSparks { at: pos, front };
    net::to_near(host, level, pos.map(f64::from), EFFECT_RANGE, &message);
}

/// The original measures the distance from the one who did it, not from the block.
fn send(host: &mut dyn ServerHost, by: EntityRef, message: &Message) {
    if let (Some(level), Some(from)) = (by.level(&*host), by.position(&*host)) {
        net::to_near(host, level, from, EFFECT_RANGE, message);
    }
}

// The client's side.

/// The handler of these messages; any other is left alone.
pub fn receive(host: &mut dyn ClientHost, message: &Message) {
    match *message {
        Message::Sparkle { at, colour, count } => {
            let kind = (colour != ANY_COLOUR).then(|| colour.into());
            particle_light::block_sparkle(host, at, kind, count.into());
        }
        Message::Bubbles { at, rgb } => {
            for _ in 0..particles::count_here(host, 1) {
                for spot in bubble_spots(at, particles::draws()) {
                    particle_block::crucible_bubble(host, spot, rgb);
                }
            }
        }
        Message::FurnaceSparks { at, front } => {
            for _ in 0..SPARKS {
                particle_block::furnace_lava(host, at, front);
            }
        }
        Message::WispZap { source, target } => {
            let end = |id: i32| host.entity(id.cast_unsigned());
            if let (Some(source), Some(target)) = (end(source), end(target))
                && let (Some(from), Some(eyes)) = (source.position(host), target.eye_position(host))
            {
                keep(&mut zaps(), zap(from, eyes));
            }
        }
        _ => {}
    }
}

/// The zaps that came since the last call, for whoever draws the bolts to ask for each client tick.
pub fn take_zaps() -> Vec<Zap> {
    std::mem::take(&mut *zaps())
}

fn zaps() -> MutexGuard<'static, Vec<Zap>> {
    ZAPS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn keep(zaps: &mut Vec<Zap>, zap: Zap) {
    if zaps.len() >= MAX_ZAPS {
        zaps.remove(0);
    }
    zaps.push(zap);
}

/// From the wisp's feet to a little under the target's eyes.
fn zap(from: [f64; 3], [x, y, z]: [f64; 3]) -> Zap {
    Zap {
        from,
        to: [x, y - BELOW_EYES, z],
    }
}

/// One bubble on each side of the block (west, east, north, south), by eight draws of 0 to 1.
fn bubble_spots(pos: [i32; 3], d: [f32; 8]) -> [[f64; 3]; 4] {
    [
        [0.0, d[0], d[1]],
        [1.0, d[2], d[3]],
        [d[4], d[5], 0.0],
        [d[6], d[7], 1.0],
    ]
    .map(|off| std::array::from_fn(|i| f64::from(pos[i]) + f64::from(off[i])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bubble_is_on_each_of_the_four_sides() {
        let spots = bubble_spots([10, -5, 3], [0.25, 0.5, 0.75, 0.0, 0.5, 0.25, 0.0, 0.5]);
        let expected = [
            [10.0, -4.75, 3.5],
            [11.0, -4.25, 3.0],
            [10.5, -4.75, 3.0],
            [10.0, -4.5, 4.0],
        ];
        assert_eq!(spots, expected);
    }

    #[test]
    fn a_zap_ends_below_the_eyes() {
        let zap = zap([1.0, 2.0, 3.0], [4.0, 10.7, 6.0]);
        assert_eq!(zap.from, [1.0, 2.0, 3.0]);
        assert_eq!([zap.to[0], zap.to[2]], [4.0, 6.0]);
        assert!((zap.to[1] - 10.0).abs() < 1e-9);
    }

    #[test]
    fn only_the_newest_zaps_wait() {
        let mut waiting = Vec::new();
        for n in 0..MAX_ZAPS + 2 {
            keep(&mut waiting, zap([n as f64, 0.0, 0.0], [0.0; 3]));
        }
        assert_eq!(waiting.len(), MAX_ZAPS);
        assert_eq!(waiting[0].from[0], 2.0);
        assert_eq!(waiting[MAX_ZAPS - 1].from[0], (MAX_ZAPS + 1) as f64);
    }
}
