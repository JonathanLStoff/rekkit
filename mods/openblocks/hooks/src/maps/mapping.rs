use mod_api::*;
use ox::maps::cartographer::block;

use super::builder::run_job;
use super::cartographer::{Kept, write};

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

pub fn works(host: &dyn Host, level: LevelRef, kept: &Kept) -> bool {
    kept.mapping && level.dimension().id(host).as_deref() == Some(kept.dimension.as_str())
}

pub fn draw_next(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: EntityRef,
    mut kept: Kept,
) -> Option<()> {
    let id = kept.map_id(&*host)?;
    let at = block(entity.position(&*host)?);
    if run_job(&*host, level, id, at, &mut kept.done) {
        write(host, entity, kept);
    }
    None
}
