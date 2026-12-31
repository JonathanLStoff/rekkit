//! What a block out of the world looks like (`EntityBlockRenderer`).
//!
//! The engine draws no entity type a mod declares, and has nothing that draws a chest where it
//! does not stand: so a `minecraft:block_display` follows each such block. It is never saved and
//! goes when the block does.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;

const DISPLAY: &str = "minecraft:block_display";
/// The ticks a client takes to move it to where it was last told: a late message is not seen.
const GLIDE: i32 = 2;
/// As bright as can be, at night too.
const BRIGHT: i32 = 15;

struct Picture {
    block: EntityRef,
    level: DimensionKey,
    /// As a structure file has it.
    state: Compound,
    display: Option<EntityRef>,
}

static PICTURES: Mutex<Vec<Picture>> = Mutex::new(Vec::new());

fn pictures() -> MutexGuard<'static, Vec<Picture>> {
    PICTURES.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn server_stopped() {
    pictures().clear();
}

/// Told in each tick of a block that is an entity: from the first on it is shown.
pub fn seen(block: EntityRef, level: LevelRef, state: &Compound) {
    let level = level.dimension();
    let mut pictures = pictures();
    if !pictures
        .iter()
        .any(|p| p.block == block && p.level == level)
    {
        pictures.push(Picture {
            block,
            level,
            state: state.clone(),
            display: None,
        });
    }
}

/// The entity a client sees in the place of `block`.
pub fn display(block: EntityRef) -> Option<EntityRef> {
    let pictures = pictures();
    pictures.iter().find(|p| p.block == block)?.display
}

/// Puts the pictures of `level`, which has just ticked, where their blocks are now, and removes
/// those whose block is gone.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = level.dimension();
    // Its own statement: the lock must be free again before the game is asked anything.
    let mine: Vec<Picture> = pictures().extract_if(.., |p| p.level == here).collect();
    for mut picture in mine {
        if follow(host, level, &mut picture) || !remove(host, &mut picture) {
            pictures().push(picture);
        }
    }
}

/// False when the block is not in `level` any more.
fn follow(host: &mut dyn ServerHost, level: LevelRef, picture: &mut Picture) -> bool {
    let block = picture.block;
    let here = host.entity_is_valid(block)
        && block
            .level(&*host)
            .is_some_and(|now| now.dimension() == picture.level);
    let Some(at) = block.position(&*host).filter(|_| here) else {
        return false;
    };
    match picture.display {
        Some(display) if host.entity_is_valid(display) => {
            if display.position(&*host) != Some(at) {
                display.teleport_to(host, at, None);
            }
        }
        _ => picture.display = show(host, level, at, &picture.state),
    }
    true
}

/// False when it is still there: the next tick tries again.
fn remove(host: &mut dyn ServerHost, picture: &mut Picture) -> bool {
    let there = |display: &EntityRef| host.entity_is_valid(*display);
    let Some(display) = picture.display.filter(there) else {
        return true;
    };
    display.discard(host)
}

fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    state: &Compound,
) -> Option<EntityRef> {
    let mut light = Compound::new();
    light.insert("sky".into(), Tag::Int(BRIGHT));
    light.insert("block".into(), Tag::Int(BRIGHT));
    let mut data = Compound::new();
    data.insert("block_state".into(), Tag::Compound(state.clone()));
    data.insert("brightness".into(), Tag::Compound(light));
    data.insert("teleport_duration".into(), Tag::Int(GLIDE));
    let id = host.summon(level.dimension_id(), DISPLAY, at, data)?;
    let entity = host.entity(id)?;
    if !entity.set_saved(host, false) {
        // One left behind in a save would have no block.
        log::warn!("a carried block at {at:?} is not seen: its {DISPLAY} would be saved");
        entity.discard(host);
        return None;
    }
    if let Some(display) = host.display(entity) {
        // The block's middle is over the entity's, its foot at the entity's feet.
        let shape = Transformation {
            translation: [-0.5, 0.0, -0.5],
            ..Transformation::IDENTITY
        };
        display.set_transformation(host, shape);
    }
    Some(entity)
}
