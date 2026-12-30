use std::sync::Mutex;

use blood_magic::spell::effect::SpellEffect;
use blood_magic::spell::impact::simple_shot::Shot as SimpleShot;
use blood_magic::spell::paradigm::Caster;
use blood_magic::spell::projectile::{self, Shooter, Shot, Step};
use blood_magic::spell::simple::Throw;
use blood_magic::world::{View, World};
use mod_api::*;
use rekkit_hooks::Game;

use super::acts;

const DISPLAY: &str = "minecraft:item_display";
const SNOWBALL: &str = "minecraft:snowball";

const LOOK_PREFIX: &str = "blood_magic:projectile_";

const ENERGY_BLAST: &str = "energy_blast";

const SCALE: f32 = 0.1;

const CAP: usize = 256;

struct Live {
    dimension: String,
    shot: Shot,
    display: u32,
}

static LIVE: Mutex<Vec<Live>> = Mutex::new(Vec::new());

pub fn register(_r: &mut dyn Registrar) {}

pub fn launch(
    host: &mut dyn ServerHost,
    level: LevelRef,
    caster: &Caster,
    effects: &[SpellEffect],
) {
    let shot = {
        let mut view = acts::view(host, level);
        let mut random = || view.random();
        projectile::launch(effects, caster, &mut random)
    };
    spawn(host, level, shot, ENERGY_BLAST);
}

pub(super) fn throw(
    host: &mut dyn ServerHost,
    level: LevelRef,
    throw: Throw,
    caster: &Caster,
    speed: f64,
    inaccuracy: f64,
) {
    let look = look_of(&throw.shot);
    let shot = {
        let mut view = acts::view(host, level);
        let mut random = || view.random();
        projectile::throw(throw, caster, speed, inaccuracy, &mut random)
    };
    spawn(host, level, shot, look);
}

fn look_of(shot: &SimpleShot) -> &'static str {
    match shot {
        SimpleShot::Fire { .. } => "fire",
        SimpleShot::Ice { .. } => "ice",
        SimpleShot::WindGust => "wind_gust",
        SimpleShot::LightningBolt { .. } => "lightning",
        SimpleShot::Holy { .. } => "holy",
        SimpleShot::Explosion { .. } => "explosion",
        SimpleShot::Mud { .. } => "mud",
        SimpleShot::Water { .. } => "water",
        SimpleShot::Teleport
        | SimpleShot::TeleportOther
        | SimpleShot::BloodLight
        | SimpleShot::EnergyBlast { .. }
        | SimpleShot::BazookaMain
        | SimpleShot::BazookaShard { .. } => ENERGY_BLAST,
    }
}

fn spawn(host: &mut dyn ServerHost, level: LevelRef, shot: Shot, look: &str) {
    let dimension = level.dimension_id().to_string();
    if count(&dimension) >= CAP {
        log::error!(
            "blood_magic:complex_spell_crystal: {CAP} projectiles are already in flight on this level; this cast did nothing"
        );
        return;
    }
    let Some(display) = summon(host, level, shot.pos, look) else {
        return;
    };
    if let Ok(mut all) = LIVE.lock() {
        all.push(Live {
            dimension,
            shot,
            display,
        });
    }
}

pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id().to_string();
    let mut live = take(&dimension);
    if live.is_empty() {
        return;
    }
    let shooters: Vec<Option<Shooter>> = live
        .iter()
        .map(|l| shooter_of(host, level, l.shot.shooter))
        .collect();
    let now = Game::at(host, level).game_time();
    let steps: Vec<Step> = run(host, level, now, |world| {
        live.iter_mut()
            .zip(shooters)
            .map(|(l, shooter)| projectile::step(&mut l.shot, shooter, world))
            .collect()
    });
    for (l, step) in live.iter().zip(&steps) {
        let Some(landed) = &step.landed else {
            continue;
        };
        let mut index = 0;
        while run(host, level, now, |world| {
            projectile::land(&l.shot, landed, index, world)
        }) {
            index += 1;
        }
    }
    let mut keep = Vec::new();
    let mut spawned = Vec::new();
    for (mut l, step) in live.into_iter().zip(steps) {
        spawned.append(&mut l.shot.spawned);
        if step.ended {
            discard(host, l.display);
        } else {
            move_display(host, level, l.display, l.shot.pos);
            keep.push(l);
        }
    }
    if let Ok(mut all) = LIVE.lock() {
        all.extend(keep);
    }
    for shot in spawned {
        spawn(host, level, shot, ENERGY_BLAST);
    }
}

fn run<R>(
    host: &mut dyn ServerHost,
    level: LevelRef,
    now: i64,
    rule: impl FnOnce(&mut World<'_>) -> R,
) -> R {
    let (out, acts) = acts::with_budget(now, |budget| {
        let mut view = acts::view(host, level);
        let mut world = World::new(&mut view, budget, now as u64);
        let out = rule(&mut world);
        (out, world.finish())
    });
    let left = acts::carry_out(host, level, acts);
    if !left.is_empty() {
        log::error!(
            "blood_magic:complex_spell_crystal: {} projectile acts were not carried out",
            left.len()
        );
    }
    out
}

pub fn stopped(host: &mut dyn ServerHost) {
    let all = match LIVE.lock() {
        Ok(mut all) => std::mem::take(&mut *all),
        Err(_) => return,
    };
    for live in all {
        discard(host, live.display);
    }
}

fn take(dimension: &str) -> Vec<Live> {
    let Ok(mut all) = LIVE.lock() else {
        return Vec::new();
    };
    let (mine, rest): (Vec<Live>, Vec<Live>) = std::mem::take(&mut *all)
        .into_iter()
        .partition(|live| live.dimension == dimension);
    *all = rest;
    mine
}

fn count(dimension: &str) -> usize {
    LIVE.lock().map_or(0, |all| {
        all.iter()
            .filter(|live| live.dimension == dimension)
            .count()
    })
}

fn summon(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3], look: &str) -> Option<u32> {
    let id = host.summon(level.dimension_id(), DISPLAY, at, Compound::default())?;
    let entity = host.entity(id)?;
    let game = Game::at(host, level);
    let Some(display) = game.host.display(entity) else {
        entity.discard(game.host);
        return None;
    };
    if let Some(mut stack) = game.key(SNOWBALL).map(ItemStack::of) {
        let mut patch = Compound::default();
        patch.insert(
            "minecraft:item_model".into(),
            Tag::String(format!("{LOOK_PREFIX}{look}").as_str().into()),
        );
        match stack.apply_components(&patch) {
            Ok(()) => {
                let _ = display.set_item(game.host, Some(stack));
            }
            Err(error) => log::error!("blood_magic: a shot's texture could not be set: {error:?}"),
        }
    }
    let quad = Transformation {
        scale: [SCALE; 3],
        ..Transformation::IDENTITY
    };
    let _ = display.set_transformation(game.host, quad);
    let _ = display.set_billboard(game.host, Billboard::Center);
    Some(id)
}

fn discard(host: &mut dyn ServerHost, id: u32) {
    if let Some(entity) = host.entity(id) {
        entity.discard(host);
    }
}

fn move_display(host: &mut dyn ServerHost, level: LevelRef, id: u32, to: [f64; 3]) {
    if let Some(entity) = host.entity(id) {
        entity.teleport_to_level(host, level.dimension_id(), to, None);
    }
}

fn shooter_of(host: &mut dyn ServerHost, level: LevelRef, id: u32) -> Option<Shooter> {
    let entity = host.entity(id)?;
    if entity.level(&*host)?.dimension() != level.dimension() {
        return None;
    }
    let pos = entity.position(&*host)?;
    let player = host
        .living(entity)
        .and_then(|living| living.player(&*host))
        .is_some();
    Some(Shooter { pos, player })
}
