pub mod blast;
pub mod cannon;
pub mod cannon_ball;
pub mod dummy;
pub mod dynamite;
pub mod flail;
pub mod models;
pub mod planes;
pub mod projectile;
pub mod seat;
pub mod shots;
pub mod thrown;

use mod_api::*;

type Declared = (&'static str, f64, f64, i32, i32);
const TYPES: [Declared; 12] = [
    ("spear", 0.5, 0.5, 1, 5),
    ("knife", 0.5, 0.5, 1, 5),
    ("javelin", 0.5, 0.5, 1, 5),
    ("musket_bullet", 0.5, 0.5, 1, 5),
    ("crossbow_bolt", 0.5, 0.5, 1, 5),
    ("blowgun_dart", 0.5, 0.5, 1, 5),
    ("dynamite", 0.5, 0.5, 1, 5),
    ("flail", 0.5, 0.5, 1, 2),
    ("cannon", 1.5, 1.0, 2, 16),
    ("cannon_ball", 0.5, 0.5, 2, 5),
    ("blunder_shot", 0.5, 0.5, 1, 5),
    ("training_dummy", 1.5, 1.9, 2, 16),
];

fn declare(
    r: &mut dyn Registrar,
    (path, width, height, chunks, interval): Declared,
) -> Result<(), GeneralEntityRegistrationError> {
    let save = if path == "flail" {
        GeneralSavePolicy::NoSave
    } else {
        GeneralSavePolicy::Save
    };
    r.declare_general_entity(
        path,
        GeneralEntityCategory::Misc,
        width,
        height,
        save,
        true,
        chunks,
        interval,
        1,
        &[],
    )?;
    if matches!(path, "cannon" | "training_dummy") {
        r.set_general_entity_pickable(path, true)?;
        r.set_general_entity_collidable(path, true)?;
    }
    Ok(())
}

pub fn register(r: &mut dyn Registrar) {
    for declared in TYPES {
        if let Err(error) = declare(r, declared) {
            log::error!("balkons_weaponmod:{} not declared: {error:?}", declared.0);
        }
    }
    projectile::register(r);
    shots::register(r);
    thrown::register(r);
    flail::register(r);
    dynamite::register(r);
    blast::register(r);
    cannon::register(r);
    seat::register(r);
    cannon_ball::register(r);
    dummy::register(r);
    models::register(r);
}

pub fn register_entity_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    shots::register_renderers(event);
    thrown::register_renderers(event);
    flail::register_renderers(event);
    dynamite::register_renderers(event);
    cannon::register_renderers(event);
    cannon_ball::register_renderers(event);
    dummy::register_renderers(event);
}
