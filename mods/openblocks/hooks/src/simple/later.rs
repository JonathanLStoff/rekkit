//! What a block's own hooks have to leave to the end of their level's tick: they can change blocks
//! there, or only read them, but never drop an item.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use mod_api::{ItemStack, LevelDimension, LevelRef, ServerHost};
use rekkit_hooks::game::Game;

use super::{ropeladder, sponge};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// Drops one of this item; its block is gone already.
    Drop(&'static str),
    /// Drops and removes the rope ladder at this place: the one above it went.
    Rope,
    /// Turns the sponge at this place into fire: it took lava in.
    Burn,
}

/// By the name of the dimension.
type Jobs = HashMap<String, Vec<([i32; 3], Job)>>;

static JOBS: LazyLock<Mutex<Jobs>> = LazyLock::new(Mutex::default);

fn jobs() -> MutexGuard<'static, Jobs> {
    JOBS.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn note(dimension: &LevelDimension, pos: [i32; 3], job: Job) {
    jobs()
        .entry(dimension.key().id().to_string())
        .or_default()
        .push((pos, job));
}

pub fn waits(dimension: &LevelDimension, pos: [i32; 3], job: Job) -> bool {
    let jobs = jobs();
    let mut waiting = jobs.get(dimension.key().id()).into_iter().flatten();
    waiting.any(|&noted| noted == (pos, job))
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    if jobs().is_empty() {
        return;
    }
    let mut game = Game::at(host, level);
    let Some(dimension) = level.dimension().id(&*game.host) else {
        return;
    };
    // A job may leave another one: a rope ladder that goes leaves the next one below it.
    loop {
        let Some(now) = jobs().remove(&dimension) else {
            return;
        };
        for (pos, job) in now {
            match job {
                Job::Drop(item) => {
                    if let Some(stack) = game.key(item).map(ItemStack::of) {
                        let _ = level.pop_resource(game.host, pos, stack);
                    }
                }
                Job::Burn => sponge::burn(&mut game, pos),
                Job::Rope => ropeladder::fall(&mut game, pos),
            }
        }
    }
}

/// Nothing carries over into the next world.
pub fn stopped() {
    jobs().clear();
}
