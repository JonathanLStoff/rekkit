use mod_api::*;
use rekkit_hooks::Game;
use std::sync::OnceLock;
use tc::focus::{FocusKind, FocusStack};

const MAGIC: &str = "minecraft:magic";
const STEP: f64 = 0.5;
const SHOCK_RANGE: f64 = 3.0;
const ENLARGE_STEP: f64 = 1.5;
const ALCHEMY_BURN: i32 = 100;
const SHOCK_CHAIN_BONUS: f32 = 2.0;
const FROST_RANGE: f64 = 16.0;
const FIRE_RANGE: f64 = 6.0;
const FIRE_CONE: f64 = 0.9;
const FIRE_BLOCKS: i32 = 4;
const BURN_TICKS: i32 = 100;
const SLOW_TICKS: i32 = 100;
const JAG: f64 = 0.15;

static LOOKS: OnceLock<[ParticleKey; 3]> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    LOOKS.get_or_init(|| {
        [
            "minecraft:flame",
            "minecraft:snowflake",
            "minecraft:electric_spark",
        ]
        .map(|id| r.particle_key(id))
    });
}

pub fn cast(game: &mut Game<'_>, focus: &FocusStack) -> bool {
    let Some([eye, view]) = game.sight() else {
        return false;
    };
    match focus.kind {
        FocusKind::Fire => fire(game, eye, view, focus),
        FocusKind::Frost => frost(game, eye, view, focus),
        FocusKind::Shock => shock(game, eye, view, focus),
        _ => return false,
    }
    true
}

fn living_in(game: &Game<'_>, at: [f64; 3]) -> Vec<EntityRef> {
    let lo = at.map(|v| v - STEP);
    let hi = at.map(|v| v + STEP);
    let me = game
        .player
        .and_then(|uuid| game.host.player(uuid))
        .map(|p| p.entity());
    game.level
        .entities_in(&*game.host, lo, hi)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| Some(*e) != me && game.host.living(*e).is_some())
        .collect()
}

fn along(eye: [f64; 3], view: [f64; 3], distance: f64) -> impl Iterator<Item = [f64; 3]> {
    let steps = (distance / STEP) as i32;
    (1..=steps).map(move |i| std::array::from_fn(|k| eye[k] + view[k] * STEP * f64::from(i)))
}

pub fn first_living(
    game: &Game<'_>,
    eye: [f64; 3],
    view: [f64; 3],
    range: f64,
) -> Option<EntityRef> {
    along(eye, view, range).find_map(|p| living_in(game, p).into_iter().next())
}

pub fn hurt(game: &mut Game<'_>, entity: EntityRef, amount: f32) {
    entity.hurt(&mut *game.host, MAGIC, amount, None, None);
}

fn puff(game: &mut Game<'_>, look: usize, points: impl Iterator<Item = [f64; 3]>) {
    let Some(key) = LOOKS.get().map(|keys| keys[look]) else {
        return;
    };
    for p in points {
        let options = ParticleOptions::simple(key);
        game.level
            .send_particles(game.host, &options, None, p, [0.05; 3], 0.0, 1);
    }
}

fn fire(game: &mut Game<'_>, eye: [f64; 3], view: [f64; 3], focus: &FocusStack) {
    game.play_sound("minecraft:block.fire.ambient", eye, 0.33, 2.0);
    puff(game, 0, along(eye, view, FIRE_RANGE));
    let mut targets = Vec::new();
    for p in along(eye, view, FIRE_RANGE) {
        for entity in living_in(game, p) {
            let Some(at) = entity.position(&*game.host) else {
                continue;
            };
            let d: [f64; 3] = std::array::from_fn(|k| at[k] - eye[k]);
            let len = d.iter().map(|v| v * v).sum::<f64>().sqrt();
            let dot: f64 = d.iter().zip(view).map(|(a, b)| a * b).sum();
            if len <= FIRE_RANGE && dot / len.max(1e-6) >= FIRE_CONE && !targets.contains(&entity) {
                targets.push(entity);
            }
        }
    }
    for entity in targets {
        entity.set_remaining_fire_ticks(
            &mut *game.host,
            BURN_TICKS + ALCHEMY_BURN * i32::from(focus.rank("alchemists_fire")),
        );
        hurt(game, entity, 2.0 + f32::from(focus.potency()));
    }
    for i in 1..=FIRE_BLOCKS {
        let p: [f64; 3] = std::array::from_fn(|k| eye[k] + view[k] * f64::from(i));
        let pos = p.map(|v| v.floor() as i32);
        let below = [pos[0], pos[1] - 1, pos[2]];
        if game.native_block(pos) == "minecraft:air" && game.native_block(below) != "minecraft:air"
        {
            game.set_block(pos, "minecraft:fire");
            break;
        }
    }
}

fn frost(game: &mut Game<'_>, eye: [f64; 3], view: [f64; 3], focus: &FocusStack) {
    game.play_sound("minecraft:block.glass.break", eye, 0.4, 1.4);
    puff(game, 1, along(eye, view, FROST_RANGE));
    let Some(entity) = first_living(game, eye, view, FROST_RANGE) else {
        return;
    };
    hurt(game, entity, 2.0 + f32::from(focus.potency()));
    let Some(key) = game.host.effect_key("minecraft:slowness") else {
        return;
    };
    if let Some(living) = game.host.living(entity) {
        let level = if focus.rank("alchemists_frost") > 0 {
            1
        } else {
            0
        };
        let effect = ActiveEffect::new(key, SLOW_TICKS, level, false, true, true);
        living.add_effect(&mut *game.host, &effect);
    }
}

fn shock(game: &mut Game<'_>, eye: [f64; 3], view: [f64; 3], focus: &FocusStack) {
    game.play_sound("minecraft:entity.lightning_bolt.thunder", eye, 0.25, 1.0);
    let range = SHOCK_RANGE + ENLARGE_STEP * f64::from(focus.rank("enlarge"));
    let jagged = along(eye, view, range).enumerate().map(|(i, p)| {
        let side = if i % 2 == 0 { JAG } else { -JAG };
        [p[0], p[1] + side, p[2]]
    });
    puff(game, 2, jagged);
    if let Some(entity) = first_living(game, eye, view, range) {
        let chain = if focus.rank("chainlightning") > 0 {
            SHOCK_CHAIN_BONUS
        } else {
            0.0
        };
        hurt(game, entity, 4.0 + chain + f32::from(focus.potency()));
    }
}
