//! Thermal Foundation's fluids acting on an entity that stands in them (from `entity_tick_pre`),
//! and the redstone signal of redstone and mana fluid blocks (block parts).
//! The fluid is read from the block at the entity's feet: shortcut: a body in the upper half of a
//! pool is not seen, upgrade when a fluid-presence hook exists. Ender and mana teleports use the
//! fluid's block as the Java does, and land only where the block is air (shortcut: air, not the
//! Java's non-solid test).

use mod_api::*;
use rekkit_hooks::Game;
use thermal::fluid_effect::{
    Fluid, cryotheum_damage, fluid_of_block, motion_in, potions, redstone_power, teleport_target,
};

pub fn register(r: &mut dyn Registrar) {
    // One block serves the source and the flowing form: only the fluid has a `flowing_` id.
    for name in ["thermal_expansion:redstone", "thermal_expansion:mana"] {
        let key = r.block_key(name);
        r.block_part(key, FluidSignal);
    }
}

/// Redstone and mana fluid blocks: their signal, and that wire beside them connects.
struct FluidSignal;

#[mod_api::horizon_part]
impl BlockPart for FluidSignal {
    fn is_signal_source(&self, _: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        event.source = true;
    }

    fn block_signal(&self, level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        let at = [event.pos.x, event.pos.y, event.pos.z];
        let Some(state) = level.block_state(at) else {
            return;
        };
        let Some(fluid) = level.state_block(state).and_then(fluid_of_block) else {
            return;
        };
        let fluid_level = level
            .state_property(state, "level")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        event.signal = redstone_power(fluid, fluid_level);
    }
}

/// Runs the fluid's rules for the entity `entity` ticking now. Returns at once when the block at
/// its feet is not one of this mod's fluids.
pub fn entity_tick(host: &mut dyn ServerHost, entity: u32) {
    let Some(handle) = host.entity(entity) else {
        return;
    };
    let Some([x, y, z]) = handle.position(&*host) else {
        return;
    };
    let feet = [x.floor() as i32, y.floor() as i32, z.floor() as i32];
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let Some(fluid) = fluid_of_block(&game.native_block(feet)) else {
        return;
    };
    let kind = handle
        .kind(&*game.host)
        .map(|k| k.id(&*game.host).to_string())
        .unwrap_or_default();
    let tick = game.game_time();
    let living = game.host.living(handle);

    if fluid == Fluid::Cryotheum {
        let _ = handle.set_remaining_fire_ticks(game.host, 0);
    }
    if living.is_some()
        && let Some(motion) = handle.velocity(&*game.host)
        && let Some(next) = motion_in(fluid, motion)
    {
        let _ = handle.set_velocity(game.host, next);
    }

    // The creeper a pyrotheum takes and the zombie or creeper a cryotheum takes (both live only).
    if fluid == Fluid::Pyrotheum && kind == "minecraft:creeper" {
        if let Some(at) = handle.position(&*game.host) {
            let level = game.level;
            let _ = level.explode(
                game.host,
                None,
                at,
                6.0,
                false,
                ExplosionInteraction::Block,
                ExplosionSettings::default(),
            );
        }
        handle.discard(game.host);
        return;
    }
    if fluid == Fluid::Cryotheum
        && tick % 8 == 0
        && (kind == "minecraft:zombie" || kind == "minecraft:creeper")
    {
        if let Some(at) = handle.position(&*game.host) {
            let dimension = game.level.dimension_id();
            let _ = game
                .host
                .summon(dimension, "minecraft:snow_golem", at, Compound::default());
        }
        handle.discard(game.host);
        return;
    }

    let teleport = match fluid {
        Fluid::Ender => tick % 8 == 0,
        Fluid::Mana => tick % 4 == 0 && roll(&mut game, 100) == 0,
        _ => false,
    };
    if teleport {
        let rolls = [roll(&mut game, 17), roll(&mut game, 8), roll(&mut game, 17)];
        let [tx, ty, tz] = teleport_target(feet, rolls);
        if game.native_block([tx, ty, tz]) == "minecraft:air" {
            handle.teleport_to(
                game.host,
                [f64::from(tx) + 0.5, f64::from(ty), f64::from(tz) + 0.5],
                None,
            );
        }
    }

    let Some(living) = living else {
        return;
    };
    if tick % 8 != 0 {
        return;
    }
    for (name, ticks, amplifier) in potions(fluid, &kind) {
        if let Some(key) = game.host.effect_key(&format!("minecraft:{name}")) {
            let effect = ActiveEffect::new(key, *ticks, *amplifier, false, true, true);
            living.add_effect(game.host, &effect);
        }
    }
    if fluid == Fluid::Cryotheum
        && let Some(damage) = cryotheum_damage(&kind)
    {
        handle.hurt(game.host, "minecraft:freeze", damage, None, None);
    }
}

/// A uniform roll below `n`, as `kit::roll` in equivalent_rust_2 draws it.
fn roll(game: &mut Game, n: i32) -> i32 {
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_int_bound(n));
    roll.and_then(Result::ok).unwrap_or(0)
}
