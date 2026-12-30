//! The picture of an experience orb that does not fly.
//!
//! The engine draws no entity type a mod declares, so an empty `minecraft:item_display` follows
//! each orb. The client asks about the display before drawing it, and gets the orb there. The
//! display is never saved and goes when its orb does.

use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::xp::xp_orb_no_fly::{colour, corners, icon_of, mark};

const DISPLAY: &str = "minecraft:item_display";
const SPRITE: &str = "entity/experience/experience_orb";
/// The ticks a client takes to move the display to where it was last told.
const GLIDE: i32 = 2;

struct Picture {
    orb: EntityRef,
    level: DimensionKey,
    icon: u8,
    display: Option<EntityRef>,
}

static PICTURES: Mutex<Vec<Picture>> = Mutex::new(Vec::new());

fn pictures() -> MutexGuard<'static, Vec<Picture>> {
    PICTURES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Told in each tick of an orb: from the first on it is shown.
pub fn seen(orb: EntityRef, level: LevelRef, icon: u8) {
    let level = level.dimension();
    let mut pictures = pictures();
    if !pictures.iter().any(|p| p.orb == orb && p.level == level) {
        pictures.push(Picture {
            orb,
            level,
            icon,
            display: None,
        });
    }
}

/// Puts the displays of `level`, which has just ticked, where their orbs are now, and removes
/// those whose orb is gone.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = level.dimension();
    // Its own statement: the lock must be free again before the game is asked anything.
    let mine: Vec<Picture> = pictures().extract_if(.., |p| p.level == here).collect();
    for mut picture in mine {
        if follow(host, level, &mut picture) || !remove(host, &picture) {
            pictures().push(picture);
        }
    }
}

/// False when the orb is not in `level` any more.
fn follow(host: &mut dyn ServerHost, level: LevelRef, picture: &mut Picture) -> bool {
    let orb = picture.orb;
    let here = host.entity_is_valid(orb)
        && orb
            .level(&*host)
            .is_some_and(|now| now.dimension() == picture.level);
    let Some(at) = orb.position(&*host).filter(|_| here) else {
        return false;
    };
    match picture.display {
        Some(display) if host.entity_is_valid(display) => {
            if display.position(&*host) != Some(at) {
                display.teleport_to(host, at, None);
            }
        }
        _ => picture.display = show(host, level, at, picture.icon),
    }
    true
}

/// False when the display is still there: the next tick tries again.
fn remove(host: &mut dyn ServerHost, picture: &Picture) -> bool {
    picture
        .display
        .is_none_or(|display| !host.entity_is_valid(display) || display.discard(host))
}

fn show(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], icon: u8) -> Option<EntityRef> {
    let mut data = Compound::new();
    data.insert("teleport_duration".into(), Tag::Int(GLIDE));
    let turn = mark(icon).map(|angle| Tag::Float(angle.to_bits()));
    data.insert("Rotation".into(), Tag::List(turn.into()));
    let id = host.summon(level.dimension_id(), DISPLAY, at, data)?;
    let display = host.entity(id)?;
    if !display.set_saved(host, false) {
        // A picture left behind in a save would have no orb.
        log::warn!("an experience orb at {at:?} is not seen: its {DISPLAY} would be saved");
        display.discard(host);
        return None;
    }
    Some(display)
}

pub fn server_stopped() {
    pictures().clear();
}

/// Draws the orb, always turned to the viewer, in place of its display.
pub fn render_non_living_pre(
    host: &dyn ClientHost,
    event: &mut RenderNonLivingPreEvent<'_>,
) -> Flow {
    if event.kind != DISPLAY {
        return Flow::Continue;
    }
    let Some(picture) = icon_of([event.entity.yaw, event.entity.pitch]) else {
        return Flow::Continue;
    };
    let Some(camera) = host.camera() else {
        return Flow::Cancel;
    };
    let draw = &mut *event.draw;
    // Seven levels brighter than the place it is in.
    let light = draw.light();
    let own = ((light >> 8 & 0xFF) + 7 * 16).min(15 * 16);
    draw.set_light(light & 0xFF | own << 8);
    draw.set_shade(false);
    let (u, v) = (f32::from(picture % 4) * 4.0, f32::from(picture / 4) * 4.0);
    let sheet = [u, v, u + 4.0, v + 4.0];
    let face = corners(camera.yaw, camera.pitch);
    draw.quad(SPRITE, face, sheet, colour(event.entity.age));
    Flow::Cancel
}
