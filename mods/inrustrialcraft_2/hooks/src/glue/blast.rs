//! The mod's own explosion (`ExplosionIC2`) on the world.

use super::{fields, kit};
use ic2::blast::{Ground, blast, reach};
use mod_api::*;
use rekkit_hooks::{Game, Stack};
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Charge {
    pub power: f32,
    /// The part of what the broken blocks would drop that is left.
    pub drops: f32,
    /// The kind of damage it does.
    pub damage: &'static str,
}

/// The blast of an overloaded machine (`IC2.explodeMachineAt`).
pub const MACHINE: Charge = Charge {
    power: 2.5,
    drops: 0.75,
    damage: "minecraft:explosion",
};

/// The nuke's own kind of damage: with it come hunger and radiation for all around.
pub const NUKE: &str = "inrustrialcraft_2:nuke";
const RADIATION: &str = "inrustrialcraft_2:radiation";
/// How often radiation hurts, in ticks (`IC2Potion`).
const RADIATION_TICKS: i64 = 25;

static BURST: OnceLock<ParticleKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    BURST.get_or_init(|| r.particle_key("minecraft:explosion_emitter"));
}

struct World<'a, 'b> {
    game: &'a mut Game<'b>,
    /// The resistance of the kinds of block met so far.
    known: HashMap<BlockState, Option<f32>>,
}

impl Ground for World<'_, '_> {
    fn resistance(&mut self, pos: [i32; 3]) -> Option<f32> {
        let host = &*self.game.host;
        let state = self.game.level.block_state(host, pos)?;
        *self.known.entry(state).or_insert_with(|| {
            let air = state.block().id(host).ends_with("air");
            let states = host.block_states();
            (!air).then(|| states.explosion_resistance(state)).flatten()
        })
    }

    fn height(&self) -> (i32, i32) {
        let (low, tall) = self.game.native_world_height();
        (low, low + tall)
    }

    fn random(&mut self) -> f64 {
        const STEPS: u32 = 1 << 24;
        f64::from(kit::roll(self.game, STEPS)) / f64::from(STEPS)
    }
}

pub fn explode(game: &mut Game, center: [f64; 3], charge: &Charge) {
    let far = reach(charge.power);
    let near = game
        .level
        .entities_in(game.host, center.map(|c| c - far), center.map(|c| c + far));
    let mut near = near.unwrap_or_default();
    near.retain(|&entity| {
        game.host.living(entity).is_some() || game.host.item_entity(entity).is_some()
    });
    let bodies: Vec<_> = near
        .iter()
        .map(|entity| entity.position(game.host).unwrap_or([f64::NAN; 3]))
        .collect();
    let mut world = World {
        game,
        known: HashMap::new(),
    };
    let done = blast(center, charge.power, &bodies, &mut world);
    if charge.damage == NUKE {
        fallout(game, center);
    }
    game.play_sound("minecraft:entity.generic.explode", center, 4.0, 0.7);
    if let Some(&burst) = BURST.get() {
        let burst = ParticleOptions::simple(burst);
        game.level
            .send_particles(game.host, &burst, None, center, [0.0; 3], 0.0, 1);
    }
    for (entity, hit) in near.into_iter().zip(done.hits) {
        if hit.damage > 0 {
            entity.hurt(game.host, charge.damage, hit.damage as f32, None, None);
            if let Some(motion) = entity.velocity(game.host) {
                let motion = std::array::from_fn(|i| motion[i] + hit.push[i]);
                entity.set_velocity(game.host, motion);
            }
        }
    }
    let mut left: Vec<([i32; 3], Stack)> = Vec::new();
    for (pos, drops) in done.broken {
        let id = game.native_block(pos);
        if super::explosives::caught(game, pos, &id) {
            continue;
        }
        if drops {
            for mut stack in game.block_drops(pos) {
                let kept = |_: &u32| (kit::roll(game, 1000) as f32) < charge.drops * 1000.0;
                stack.count = (0..stack.count).filter(kept).count() as u32;
                gather(&mut left, pos, stack);
            }
        }
        game.set_block(pos, "minecraft:air");
    }
    for (pos, stack) in left {
        game.pop_resource(pos, stack);
    }
}

/// Hunger for who is within 100 blocks and radiation for who is within 30, but for a full hazmat
/// suit. The nearer, the longer.
fn fallout(game: &mut Game, center: [f64; 3]) {
    let box_of = |by: f64| center.map(|c| c + by);
    let near = game
        .level
        .entities_in(game.host, box_of(-100.0), box_of(100.0));
    for entity in near.unwrap_or_default() {
        let (Some(living), Some(at)) = (game.host.living(entity), entity.position(game.host))
        else {
            continue;
        };
        if fields::in_hazmat(game, living) {
            continue;
        }
        let far = (0..3)
            .map(|i| (at[i] - center[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        for (effect, ticks) in [
            ("minecraft:hunger", 120.0 * (100.0 - far)),
            (RADIATION, 80.0 * (30.0 - far)),
        ] {
            if ticks < 1.0 {
                continue;
            }
            if let Some(key) = game.host.effect_key(effect) {
                let effect = ActiveEffect::new(key, ticks as i32, 0, false, true, true);
                living.add_effect(game.host, &effect);
            }
        }
    }
}

/// Radiation hurts by one more than its level. The mod only ever gives its first level, whose
/// rate this is.
pub fn irradiate(host: &mut dyn ServerHost, id: u32) {
    let Some(game) = Game::new(host) else {
        return;
    };
    if (game.game_time() + i64::from(id)) % RADIATION_TICKS != 0 {
        return;
    }
    let host = game.host;
    let Some(entity) = host.entity(id) else {
        return;
    };
    let (Some(living), Some(key)) = (host.living(entity), host.effect_key(RADIATION)) else {
        return;
    };
    let effects = living.effects(&*host).unwrap_or_default();
    if let Some(effect) = effects.iter().find(|effect| effect.id == key) {
        entity.hurt(host, RADIATION, (effect.amplifier + 1) as f32, None, None);
    }
}

/// Puts what fell near each other on one pile.
fn gather(left: &mut Vec<([i32; 3], Stack)>, pos: [i32; 3], stack: Stack) {
    if stack.count == 0 {
        return;
    }
    let cell = |pos: [i32; 3]| (pos[0].div_euclid(2), pos[2].div_euclid(2));
    let pile = left.iter_mut().rev().find(|(at, pile)| {
        let same =
            pile.item == stack.item && pile.damage == stack.damage && pile.extra == stack.extra;
        same && cell(*at) == cell(pos) && pile.count + stack.count <= 64
    });
    match pile {
        Some((_, pile)) => pile.count += stack.count,
        None => left.push((pos, stack)),
    }
}
