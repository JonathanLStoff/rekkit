use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;

const DISPLAY: &str = "minecraft:block_display";
const GLIDE: i32 = 2;

struct Picture {
    block: EntityRef,
    level: DimensionKey,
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

pub fn display(block: EntityRef) -> Option<EntityRef> {
    let pictures = pictures();
    pictures.iter().find(|p| p.block == block)?.display
}

pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = level.dimension();
    let mine: Vec<Picture> = pictures().extract_if(.., |p| p.level == here).collect();
    for mut picture in mine {
        if follow(host, level, &mut picture) || !remove(host, &mut picture) {
            pictures().push(picture);
        }
    }
}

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
    let mut data = Compound::new();
    data.insert("block_state".into(), Tag::Compound(state.clone()));
    data.insert("teleport_duration".into(), Tag::Int(GLIDE));
    let id = host.summon(level.dimension_id(), DISPLAY, at, data)?;
    let entity = host.entity(id)?;
    if !entity.set_saved(host, false) {
        log::warn!("a carried block at {at:?} is not seen: its {DISPLAY} would be saved");
        entity.discard(host);
        return None;
    }
    if let Some(display) = host.display(entity) {
        let shape = Transformation {
            translation: [-0.5, 0.0, -0.5],
            ..Transformation::IDENTITY
        };
        display.set_transformation(host, shape);
    }
    Some(entity)
}
