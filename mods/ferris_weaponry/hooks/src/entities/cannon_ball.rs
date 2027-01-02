use super::cannon::CANNON_BALL;
use super::projectile::{self, Air, Flight, Projectile};
use super::{blast, seat};
use ferris_weaponry::flight::{Kind, Landing, Shot};
use mod_api::*;
use std::sync::{Arc, Mutex, PoisonError};

const SPRITE: &str = "ferris_weaponry:entity/cannon_ball";
const WIDTH: f32 = 0.7;

static SHOOTER: Mutex<Option<EntityRef>> = Mutex::new(None);

struct Ball;

impl Projectile for Ball {
    fn on_ground_hit(&self, air: &mut Air<'_>, _: &mut Flight, landing: &Landing) {
        let Landing::Blast(crater) = landing else {
            return;
        };
        let breaks = blast::setting(blast::CANNON_BREAKS_BLOCKS);
        set_shooter(air.shooter);
        blast::explode(air.host, air.level, air.entity, *crater, breaks);
        set_shooter(None);
    }
}

fn set_shooter(shooter: Option<EntityRef>) {
    *SHOOTER.lock().unwrap_or_else(PoisonError::into_inner) = shooter;
}

pub fn spare_shooter(event: &mut ExplosionDetonateEvent<'_>) {
    let shooter = *SHOOTER.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(shooter) = shooter else {
        return;
    };
    let cannon = seat::ridden_by(shooter);
    event
        .entities
        .retain(|&target| target != shooter && Some(target) != cannon);
}

pub fn register(r: &mut dyn Registrar) {
    projectile::attach(r, Kind::CannonBall, Ball);
}

pub fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    shot: Shot,
    shooter: Option<EntityRef>,
) -> Option<EntityRef> {
    let ball = host.item_key(&Identifier::parse(CANNON_BALL).ok()?)?;
    let mut flight = Flight::new(shot);
    flight.stack = Some(ItemStack::of(ball).to_nbt(host)?);
    projectile::spawn(host, level, flight, shooter)
}

struct Cube;

impl EntityRenderer for Cube {
    fn submit(
        &self,
        _: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        draw.push();
        draw.scale([WIDTH; 3]);
        draw.translate([-0.5; 3]);
        let faces = [Some(CubeFace::new(SPRITE)); 6];
        draw.cube([0.0; 3], [16.0; 3], faces, super::planes::WHITE);
        draw.pop();
        Ok(())
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    let id = projectile::entity_id(Kind::CannonBall);
    event.renderers.register(id, Arc::new(Cube));
}
