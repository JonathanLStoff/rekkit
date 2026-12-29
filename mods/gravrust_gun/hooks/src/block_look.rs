//! How a block in flight looks: the block it was, in its state, full size and never turned.
//!
//! The engine draws no entity type a mod declares on a client: a renderer registered for one is
//! never asked. So each block in flight is followed by a `minecraft:block_display` that shows its
//! state. The display is only a picture: it is never saved, and goes when the block does.

use crate::flying_block::{KIND, carried_state, middle};
use mod_api::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

const DISPLAY: &str = "minecraft:block_display";

/// From the middle of the entity, where the display is and takes its light, to the block's
/// lower north-west corner.
const CORNER: [f32; 3] = [-0.5; 3];
/// The ticks a client takes to move it to where it was last told.
const GLIDE: i32 = 2;
/// Times 64 blocks: seen from as far as the block itself is tracked.
const VIEW_RANGE: f32 = 2.5;

/// On each of our displays, to know one that came back from a save.
const MARK: &str = "gravrust_gun.picture";

/// A block in flight and what shows it.
#[derive(Debug, PartialEq)]
struct Picture<E, L> {
    block: E,
    level: L,
    display: Option<E>,
}

/// Every block in flight that has been seen, by the level it was seen in.
#[derive(Debug)]
struct Pictures<E, L>(Vec<Picture<E, L>>);

impl<E: Copy + PartialEq, L: Copy + PartialEq> Pictures<E, L> {
    /// One that has changed level gets a new picture: the old level removes the old one.
    fn see(&mut self, block: E, level: L) {
        let known = |picture: &Picture<E, L>| picture.block == block && picture.level == level;
        if !self.0.iter().any(known) {
            self.0.push(Picture {
                block,
                level,
                display: None,
            });
        }
    }

    fn take(&mut self, level: L) -> Vec<Picture<E, L>> {
        self.0
            .extract_if(.., |picture| picture.level == level)
            .collect()
    }

    fn shows_with(&self, display: E) -> bool {
        self.0
            .iter()
            .any(|picture| picture.display == Some(display))
    }
}

static PICTURES: Mutex<Pictures<EntityRef, DimensionKey>> = Mutex::new(Pictures(Vec::new()));

fn pictures() -> MutexGuard<'static, Pictures<EntityRef, DimensionKey>> {
    PICTURES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Told when a block in flight is made and in each of its ticks: from the first on it is shown.
pub fn in_flight(block: EntityRef, level: LevelRef) {
    pictures().see(block, level.dimension());
}

/// Puts the displays in `level`, which has just ticked, where their blocks are now, and removes
/// those whose block is gone, for whatever reason.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    // Its own statement: the lock must be free again before the game is asked anything.
    let here = pictures().take(level.dimension());
    for mut picture in here {
        if follow(host, level, &mut picture) || !remove(host, &picture) {
            pictures().0.push(picture);
        }
    }
}

/// False when the block is not in `level` any more.
fn follow(
    host: &mut dyn ServerHost,
    level: LevelRef,
    picture: &mut Picture<EntityRef, DimensionKey>,
) -> bool {
    let block = picture.block;
    let here = host.entity_is_valid(block)
        && block
            .level(&*host)
            .is_some_and(|now| now.dimension() == level.dimension());
    let Some(at) = block.position(&*host).filter(|_| here).map(middle) else {
        return false;
    };
    match picture.display {
        Some(display) if host.entity_is_valid(display) => {
            if display.position(&*host) != Some(at) {
                display.teleport_to(host, at, None);
            }
        }
        _ => picture.display = show(host, level, block, at),
    }
    true
}

/// False when the display is still there: the next tick tries again.
fn remove(host: &mut dyn ServerHost, picture: &Picture<EntityRef, DimensionKey>) -> bool {
    picture
        .display
        .is_none_or(|display| !host.entity_is_valid(display) || display.discard(host))
}

/// Whether `entity` is one of our displays, which stay in the level of their block.
pub fn is_ours(entity: EntityRef) -> bool {
    pictures().shows_with(entity)
}

/// Keeps out a display of ours that comes from a save. None is ever saved on purpose, and its
/// block, if there still is one, gets a new one.
pub fn entity_join_level(host: &dyn ServerHost, event: &EntityJoinLevelEvent<'_>) -> Flow {
    let left_over = event.loaded_from_disk
        && event.kind == DISPLAY
        && host
            .entity(event.entity)
            .and_then(|entity| entity.tags(host))
            .is_some_and(|tags| tags.iter().any(|tag| tag == MARK));
    if left_over {
        log::info!("a {DISPLAY} left from an earlier {KIND} is removed");
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    block: EntityRef,
    at: [f64; 3],
) -> Option<EntityRef> {
    let state = carried_state(host, block)?;
    let display = host
        .summon(level.dimension_id(), DISPLAY, at, display_data(state))
        .and_then(|id| host.entity(id));
    let Some(display) = display else {
        if first(&NOT_SHOWN) {
            log::warn!("{KIND} {} at {at:?} is not seen: no {DISPLAY}", block.id());
        }
        return None;
    };
    if !display.set_saved(host, false) && first(&MAY_STAY) {
        log::warn!("the {DISPLAY} of a {KIND} may stay behind in the save");
    }
    LAST_SHOWN.store(display.id(), Ordering::Relaxed);
    if first(&SHOWN) {
        log::info!(
            "first {KIND}: entity {} is shown by {DISPLAY} {} at {at:?}",
            block.id(),
            display.id()
        );
    }
    Some(display)
}

/// What the display is summoned with, `state` as a structure file has it.
fn display_data(state: Compound) -> Compound {
    let floats = |values: &[f32]| {
        Tag::List(
            values
                .iter()
                .map(|value| Tag::Float(value.to_bits()))
                .collect(),
        )
    };
    let unturned = || floats(&[0.0, 0.0, 0.0, 1.0]);
    let mut place = Compound::new();
    place.insert("translation".into(), floats(&CORNER));
    place.insert("scale".into(), floats(&[1.0; 3]));
    place.insert("left_rotation".into(), unturned());
    place.insert("right_rotation".into(), unturned());
    let mut data = Compound::new();
    data.insert("block_state".into(), Tag::Compound(state));
    data.insert("transformation".into(), Tag::Compound(place));
    data.insert("teleport_duration".into(), Tag::Int(GLIDE));
    data.insert("view_range".into(), Tag::Float(VIEW_RANGE.to_bits()));
    data.insert("Tags".into(), Tag::List(vec![Tag::String(MARK.into())]));
    data
}

pub fn server_stopped() {
    pictures().0.clear();
    LAST_SHOWN.store(0, Ordering::Relaxed);
}

/// The display shown last, for the log lines of a window that runs its own server; 0 is none.
static LAST_SHOWN: AtomicU32 = AtomicU32::new(0);
static SHOWN: AtomicBool = AtomicBool::new(false);
static MAY_STAY: AtomicBool = AtomicBool::new(false);
static NOT_SHOWN: AtomicBool = AtomicBool::new(false);
static ARRIVED: AtomicBool = AtomicBool::new(false);
static DRAWN: AtomicBool = AtomicBool::new(false);

/// Whether `said` was not said before in this game.
fn first(said: &AtomicBool) -> bool {
    !said.swap(true, Ordering::Relaxed)
}

/// Says once that a display reached the client.
pub fn client_tick(host: &dyn ClientHost) {
    if ARRIVED.load(Ordering::Relaxed) {
        return;
    }
    let id = LAST_SHOWN.load(Ordering::Relaxed);
    if id != 0 && host.entity(id).is_some() && first(&ARRIVED) {
        log::info!("first {KIND}: the client has its {DISPLAY} {id}");
    }
}

/// Says once that the client draws a display.
pub fn render_non_living_pre(event: &RenderNonLivingPreEvent<'_>) {
    if DRAWN.load(Ordering::Relaxed) || event.kind != DISPLAY {
        return;
    }
    let id = event.entity.id;
    if id == LAST_SHOWN.load(Ordering::Relaxed) && first(&DRAWN) {
        log::info!("first {KIND}: the client draws its {DISPLAY} {id}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_display_shows_the_state_around_the_middle() {
        let mut properties = Compound::new();
        properties.insert("type".into(), Tag::String("top".into()));
        let mut state = Compound::new();
        state.insert("Name".into(), Tag::String("minecraft:stone_slab".into()));
        state.insert("Properties".into(), Tag::Compound(properties));

        let data = display_data(state.clone());
        assert_eq!(data.get(&"block_state".into()), Some(&Tag::Compound(state)));
        let Some(Tag::Compound(place)) = data.get(&"transformation".into()) else {
            panic!("no transformation: {data:?}");
        };
        let half = Tag::Float((-0.5f32).to_bits());
        assert_eq!(
            place.get(&"translation".into()),
            Some(&Tag::List(vec![half.clone(), half.clone(), half]))
        );
        // The game takes a transformation only whole.
        for part in ["scale", "left_rotation", "right_rotation"] {
            assert!(place.get(&part.into()).is_some(), "{part}");
        }
    }

    #[test]
    fn the_display_is_marked() {
        assert_eq!(
            display_data(Compound::new()).get(&"Tags".into()),
            Some(&Tag::List(vec![Tag::String(MARK.into())]))
        );
    }

    #[test]
    fn a_block_has_one_picture_in_its_level() {
        let mut pictures = Pictures(Vec::new());
        pictures.see(1, "overworld");
        pictures.see(1, "overworld");
        pictures.see(2, "overworld");
        assert_eq!(pictures.0.len(), 2);
        pictures.0[0].display = Some(7);
        pictures.see(1, "overworld");
        assert!(pictures.shows_with(7));
        assert!(!pictures.shows_with(1));
    }

    #[test]
    fn the_level_a_block_left_still_has_its_display_to_remove() {
        let mut pictures = Pictures(Vec::new());
        pictures.see(1, "overworld");
        pictures.0[0].display = Some(7);
        pictures.see(1, "nether");
        let new = pictures.take("nether");
        assert_eq!((new.len(), new[0].display), (1, None));
        let old = pictures.take("overworld");
        assert_eq!((old.len(), old[0].display), (1, Some(7)));
        assert!(pictures.0.is_empty());
    }
}
