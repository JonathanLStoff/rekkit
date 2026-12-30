//! The picture of an item in flight.
//!
//! The engine draws no entity type a mod declares, so `minecraft:item_display`s follow each flying
//! item and show its stack as a lying one looks: floating and turning. They are never saved and go
//! when the item does.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::world::projectile::{copies, floats};

const DISPLAY: &str = "minecraft:item_display";
/// The ticks a client takes to move a display to where it was last told.
const GLIDE: i32 = 2;
/// How often a display is told how far it has turned; the client turns it evenly in between.
const TURNS: i32 = 4;

struct Picture {
    item: EntityRef,
    level: DimensionKey,
    stack: ItemStack,
    age: i32,
    displays: Vec<EntityRef>,
}

static PICTURES: Mutex<Vec<Picture>> = Mutex::new(Vec::new());

fn pictures() -> MutexGuard<'static, Vec<Picture>> {
    PICTURES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Told in each tick of a flying item: from the first on it is shown.
pub fn seen(item: EntityRef, level: LevelRef, stack: &ItemStack, age: i32) {
    let level = level.dimension();
    let mut pictures = pictures();
    let known = |p: &&mut Picture| p.item == item && p.level == level;
    if let Some(picture) = pictures.iter_mut().find(known) {
        picture.stack = stack.clone();
        picture.age = age;
    } else {
        pictures.push(Picture {
            item,
            level,
            stack: stack.clone(),
            age,
            displays: Vec::new(),
        });
    }
}

/// Puts the displays of `level`, which has just ticked, where their items are now, and removes
/// those whose item is gone.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = level.dimension();
    // Its own statement: the lock must be free again before the game is asked anything.
    let mine: Vec<Picture> = pictures().extract_if(.., |p| p.level == here).collect();
    for mut picture in mine {
        if follow(host, level, &mut picture) || !remove(host, &mut picture.displays) {
            pictures().push(picture);
        }
    }
}

/// False when the item is not in `level` any more.
fn follow(host: &mut dyn ServerHost, level: LevelRef, picture: &mut Picture) -> bool {
    let item = picture.item;
    let here = host.entity_is_valid(item)
        && item
            .level(&*host)
            .is_some_and(|now| now.dimension() == picture.level);
    let Some(at) = item.position(&*host).filter(|_| here) else {
        return false;
    };
    let copies = copies(picture.stack.count());
    let whole = picture.displays.len() == copies.len()
        && picture.displays.iter().all(|&d| host.entity_is_valid(d));
    if !whole {
        if remove(host, &mut picture.displays) {
            picture.displays = copies
                .iter()
                .map_while(|&aside| show(host, level, at, picture, aside))
                .collect();
        }
        return true;
    }
    for (&display, &aside) in picture.displays.iter().zip(copies) {
        if display.position(&*host) != Some(at) {
            display.teleport_to(host, at, None);
        }
        if picture.age % TURNS == 0
            && let Some(display) = host.display(display)
        {
            display.set_transformation(host, turned(picture.age + TURNS, aside));
            display.set_start_interpolation(host, 0);
        }
    }
    true
}

/// False when some are still there: the next tick tries again.
fn remove(host: &mut dyn ServerHost, displays: &mut Vec<EntityRef>) -> bool {
    displays.retain(|&display| host.entity_is_valid(display) && !display.discard(host));
    displays.is_empty()
}

fn turned(age: i32, [x, y, z]: [f32; 3]) -> Transformation {
    let (up, turn) = floats(age);
    let (sin, cos) = turn.sin_cos();
    let (half_sin, half_cos) = (turn / 2.0).sin_cos();
    Transformation {
        translation: [x * cos + z * sin, up + y, z * cos - x * sin],
        left_rotation: [0.0, half_sin, 0.0, half_cos],
        ..Transformation::IDENTITY
    }
}

fn show(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [f64; 3],
    picture: &Picture,
    aside: [f32; 3],
) -> Option<EntityRef> {
    let mut data = Compound::new();
    let one = ItemStack::of(picture.stack.item());
    let mut one = one.to_nbt(&*host)?;
    if let Some(components) = picture.stack.components() {
        one.insert(
            "components".into(),
            Tag::Compound(components.as_nbt().clone()),
        );
    }
    data.insert("item".into(), Tag::Compound(one));
    data.insert("item_display".into(), Tag::String("ground".into()));
    data.insert("teleport_duration".into(), Tag::Int(GLIDE));
    data.insert("interpolation_duration".into(), Tag::Int(TURNS));
    let id = host.summon(level.dimension_id(), DISPLAY, at, data)?;
    let entity = host.entity(id)?;
    if !entity.set_saved(host, false) {
        // A picture left behind in a save would have no item.
        log::warn!("a flying item at {at:?} is not seen: its {DISPLAY} would be saved");
        entity.discard(host);
        return None;
    }
    if let Some(display) = host.display(entity) {
        display.set_transformation(host, turned(picture.age, aside));
    }
    Some(entity)
}

pub fn server_stopped() {
    pictures().clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_turns_with_the_first() {
        let quarter = (std::f32::consts::FRAC_PI_2 * 20.0) as i32;
        let [x, _, z] = turned(quarter, [0.1, 0.0, 0.0]).translation;
        assert!(x.abs() < 0.01 && (z + 0.1).abs() < 0.01, "{x} {z}");
    }
}
