use super::blast;
use super::cannon::rng;
use super::planes::Planes;
use super::projectile::{self, Air, Flight, Projectile, Puff};
use balkons_weaponmod::V3;
use balkons_weaponmod::flight::{Fuse, FuseTick, Kind, Shot};
use mod_api::*;
use std::sync::Arc;

struct Stick;

impl Projectile for Stick {
    fn end_tick(&self, air: &mut Air<'_>, flight: &mut Flight) -> bool {
        let (pos, vel) = (flight.shot.pos, flight.shot.vel);
        let mut fuse = flight.fuse.unwrap_or_else(|| Fuse::dispensed(&mut air.rng));
        let burnt = fuse.tick(pos, air.in_water, &mut air.rng);
        flight.fuse = Some(fuse);
        match burnt {
            FuseTick::Burns => air.puff(Puff::Smoke, pos, [0.0; 3]),
            FuseTick::GoesOut(sound) => {
                air.play(sound, pos);
                let behind = std::array::from_fn(|i| pos[i] - vel[i] * 0.25);
                for _ in 0..8 {
                    air.puff(Puff::Poof, behind, vel);
                }
            }
            FuseTick::Dud => {}
            FuseTick::Blast(crater) => {
                let breaks = blast::setting(blast::DYNAMITE_BREAKS_BLOCKS);
                blast::explode(air.host, air.level, air.entity, crater, breaks);
                return false;
            }
        }
        true
    }
}

pub fn register(r: &mut dyn Registrar) {
    projectile::attach(r, Kind::Dynamite, Stick);
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    let id = projectile::entity_id(Kind::Dynamite);
    event.renderers.register(id, Arc::new(Planes::dynamite()));
}

pub fn throw_dynamite(
    host: &mut dyn ServerHost,
    thrower: EntityRef,
    fuse: Fuse,
) -> Option<EntityRef> {
    let level = thrower.level(host)?;
    let eye = thrower.eye_position(host)?;
    let [yaw, pitch] = thrower.rotation(host)?.map(f64::from);
    let mut rng = rng(host, level);
    let shot = Shot::thrown(Kind::Dynamite, false, eye, (yaw, pitch), 1.0, &mut rng);
    launch(host, level, shot, fuse, Some(thrower))
}

pub fn dispense_dynamite(
    host: &mut dyn ServerHost,
    level: LevelRef,
    place: V3,
    facing: V3,
) -> Option<EntityRef> {
    let mut rng = rng(host, level);
    let [x, y, z] = facing;
    let shot = if y == 0.0 {
        Shot::dispensed(Kind::Dynamite, place, (x, z), &mut rng)?
    } else {
        let (speed, spread, _) = Kind::Dynamite.dispensed()?;
        let speed = (speed, spread);
        Shot::launch(Kind::Dynamite, false, place, facing, speed, &mut rng)
    };
    let fuse = Fuse::dispensed(&mut rng);
    launch(host, level, shot, fuse, None)
}

fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shot: Shot,
    fuse: Fuse,
    thrower: Option<EntityRef>,
) -> Option<EntityRef> {
    let mut flight = Flight::new(shot);
    flight.fuse = Some(fuse);
    projectile::spawn(host, level, flight, thrower)
}
