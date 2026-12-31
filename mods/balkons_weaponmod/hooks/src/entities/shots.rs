use super::cannon::rng;
use super::planes::{Planes, WHITE};
use super::projectile::{self, Air, Flight, Projectile, Puff};
use balkons_weaponmod::V3;
use balkons_weaponmod::flight::{Kind, Shot};
use balkons_weaponmod::hits::{After, DART_EFFECT_TICKS};
use mod_api::*;
use std::sync::{Arc, Mutex, PoisonError};

const TICKS_A_SECOND: f64 = 20.0;
const LEAST_DRAW: f64 = 0.1;
const PELLETS: usize = 10;
const DART_EFFECTS: [&str; 2] = ["minecraft:poison", "minecraft:slowness"];
const BULLET_SPRITE: &str = "balkons_weaponmod:entity/musket_bullet";
const TRACER_COLOUR: u32 = 0xFFFF_FFCC;
const MOST_TRACERS: usize = 256;

struct Bullet;

impl Projectile for Bullet {
    fn end_tick(&self, air: &mut Air<'_>, flight: &mut Flight) -> bool {
        if flight.shot.stuck && air.rng.next_u64().is_multiple_of(4) {
            air.puff(Puff::Smoke, flight.shot.pos, [0.0; 3]);
        }
        true
    }
}

struct Pellet;

impl Projectile for Pellet {}

struct Bolt;

impl Projectile for Bolt {
    fn on_entity_hit(
        &self,
        air: &mut Air<'_>,
        _: &mut Flight,
        target: EntityRef,
        taken: bool,
        _: After,
    ) {
        if taken
            && let Some(living) = air.host.living(target)
            && let Some(arrows) = living.arrow_count(air.host)
        {
            living.set_arrow_count(air.host, arrows.saturating_add(1));
        }
    }
}

struct Dart;

impl Projectile for Dart {
    fn on_entity_hit(
        &self,
        air: &mut Air<'_>,
        _: &mut Flight,
        target: EntityRef,
        taken: bool,
        _: After,
    ) {
        if !taken {
            return;
        }
        let Some(living) = air.host.living(target) else {
            return;
        };
        for name in DART_EFFECTS {
            if let Some(key) = air.host.effect_key(name) {
                let ticks = DART_EFFECT_TICKS as i32;
                let effect = ActiveEffect::new(key, ticks, 0, false, true, true);
                living.add_effect(air.host, &effect);
            }
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    projectile::attach(r, Kind::Bullet, Bullet);
    projectile::attach(r, Kind::Pellet, Pellet);
    projectile::attach(r, Kind::Bolt, Bolt);
    projectile::attach(r, Kind::Dart, Dart);
}

pub fn fire_bullet(
    host: &mut dyn ServerHost,
    shooter: PlayerRef,
    aimed_ticks: i32,
) -> Option<EntityRef> {
    fire(host, Kind::Bullet, shooter, draw_after(aimed_ticks))
}

pub fn fire_pellets(host: &mut dyn ServerHost, shooter: PlayerRef) -> usize {
    (0..PELLETS)
        .filter_map(|_| fire(host, Kind::Pellet, shooter, 1.0))
        .count()
}

pub fn fire_bolt(
    host: &mut dyn ServerHost,
    shooter: PlayerRef,
    aimed_ticks: i32,
) -> Option<EntityRef> {
    fire(host, Kind::Bolt, shooter, draw_after(aimed_ticks))
}

pub fn fire_dart(
    host: &mut dyn ServerHost,
    shooter: PlayerRef,
    drawn_ticks: i32,
) -> Option<EntityRef> {
    let draw = draw_after(drawn_ticks);
    if draw < LEAST_DRAW {
        return None;
    }
    fire(host, Kind::Dart, shooter, draw)
}

pub fn dispense_bullet(
    host: &mut dyn ServerHost,
    level: LevelRef,
    place: V3,
    facing: V3,
) -> Option<EntityRef> {
    dispense(host, Kind::Bullet, level, place, facing)
}

pub fn dispense_pellets(
    host: &mut dyn ServerHost,
    level: LevelRef,
    place: V3,
    facing: V3,
) -> usize {
    (0..PELLETS)
        .filter_map(|_| dispense(host, Kind::Pellet, level, place, facing))
        .count()
}

pub fn dispense_bolt(
    host: &mut dyn ServerHost,
    level: LevelRef,
    place: V3,
    facing: V3,
) -> Option<EntityRef> {
    dispense(host, Kind::Bolt, level, place, facing)
}

pub fn dispense_dart(
    host: &mut dyn ServerHost,
    level: LevelRef,
    place: V3,
    facing: V3,
) -> Option<EntityRef> {
    dispense(host, Kind::Dart, level, place, facing)
}

fn draw_after(ticks: i32) -> f64 {
    let seconds = f64::from(ticks.max(0)) / TICKS_A_SECOND;
    ((seconds * seconds + 2.0 * seconds) / 3.0).min(1.0)
}

fn fire(host: &mut dyn ServerHost, kind: Kind, shooter: PlayerRef, draw: f64) -> Option<EntityRef> {
    let by_player = !shooter.is_creative(host)?;
    let shooter = shooter.entity();
    let level = shooter.level(host)?;
    let eye = shooter.eye_position(host)?;
    let [yaw, pitch] = shooter.rotation(host)?.map(f64::from);
    let mut rng = rng(host, level);
    let shot = Shot::thrown(kind, by_player, eye, (yaw, pitch), draw, &mut rng);
    projectile::spawn(host, level, Flight::new(shot), Some(shooter))
}

fn dispense(
    host: &mut dyn ServerHost,
    kind: Kind,
    level: LevelRef,
    place: V3,
    facing: V3,
) -> Option<EntityRef> {
    let (speed, spread, _) = kind.dispensed()?;
    let mut rng = rng(host, level);
    let shot = Shot::launch(kind, false, place, facing, (speed, spread), &mut rng);
    projectile::spawn(host, level, Flight::new(shot), None)
}

struct Ball {
    scale: f32,
    tracer: bool,
}

impl EntityRenderer for Ball {
    fn submit(
        &self,
        _: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let uv = [0.0, 0.0, 5.0, 5.0];
        draw.push();
        draw.scale([self.scale; 3]);
        for side in [1.0, -1.0] {
            let corners = [
                [0.0, -side, -1.0],
                [0.0, side, -1.0],
                [0.0, side, 1.0],
                [0.0, -side, 1.0],
            ];
            draw.quad(BULLET_SPRITE, corners, uv, WHITE);
        }
        for _ in 0..4 {
            draw.rotate_about([1.0, 0.0, 0.0], 90.0, [0.0; 3]);
            let corners = [
                [-1.0, 1.0, 0.0],
                [-1.0, -1.0, 0.0],
                [1.0, -1.0, 0.0],
                [1.0, 1.0, 0.0],
            ];
            draw.quad(BULLET_SPRITE, corners, uv, WHITE);
        }
        draw.pop();
        if self.tracer
            && let Some(pose) = draw.entity_transform()
            && pose.position != pose.previous_position
        {
            let mut tracers = TRACERS.lock().unwrap_or_else(PoisonError::into_inner);
            if tracers.len() < MOST_TRACERS {
                tracers.push((pose.position, pose.previous_position));
            }
        }
        Ok(())
    }
}

static TRACERS: Mutex<Vec<(V3, V3)>> = Mutex::new(Vec::new());

pub fn draw_tracers(event: &mut SubmitCustomGeometryEvent<'_>) {
    let tracers = std::mem::take(&mut *TRACERS.lock().unwrap_or_else(PoisonError::into_inner));
    if tracers.is_empty() {
        return;
    }
    let lines: Vec<WorldLine> = tracers
        .into_iter()
        .map(|(from, to)| WorldLine::new(from, to, TRACER_COLOUR, 1.0, WorldDepth::Tested))
        .collect();
    if let Err(error) = event.draw.lines(&lines) {
        log::debug!("pellet tracers not drawn: {error:?}");
    }
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    let bullet = Ball {
        scale: 0.07,
        tracer: false,
    };
    let pellet = Ball {
        scale: 0.04,
        tracer: true,
    };
    let shapes: [(Kind, Arc<dyn EntityRenderer>); 4] = [
        (Kind::Bullet, Arc::new(bullet)),
        (Kind::Pellet, Arc::new(pellet)),
        (Kind::Bolt, Arc::new(Planes::bolt())),
        (Kind::Dart, Arc::new(Planes::dart())),
    ];
    for (kind, shape) in shapes {
        event.renderers.register(projectile::entity_id(kind), shape);
    }
}
