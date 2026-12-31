//! Draws the sprinkler (`TileEntitySprinklerRenderer`), its pipe swinging while it works, and
//! sends up its spray.

use std::sync::OnceLock;

use mod_api::*;
use ox::machines::autoanvil_render::stand;
use ox::machines::sprinkler::WATER;
use ox::machines::sprinkler_render::{FRAME, PIPE, drops, lean, swing};
use rekkit_hooks::model_box::{ModelBox, Quad};

use super::sprinkler::read;
use super::vacuumhopper::chance;

const SPRITE: &str = "openblocks:models/sprinkler";

struct Drops {
    water: ParticleKey,
    xp: ParticleKey,
}

static DROPS: OnceLock<Drops> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = DROPS.set(Drops {
        water: r.particle_key("openblocks:water_drop"),
        xp: r.particle_key("openblocks:xp_drop"),
    });
}

fn axis(host: &dyn ClientHost, state: BlockState) -> &'static str {
    let state = host.block_state_string(state).unwrap_or_default();
    if state.contains("axis=x") { "x" } else { "z" }
}

fn faces(axis: &str, swing: f32) -> Vec<Quad> {
    let of = |(at, size, offset)| ModelBox::new(at, size, offset).quads();
    let frame = FRAME.into_iter().flat_map(of);
    let pipe = of(PIPE).into_iter().map(|(corners, uv)| {
        let corners = corners.map(|corner| lean(swing, corner));
        (corners, uv)
    });
    frame
        .chain(pipe)
        .map(|(corners, uv)| (corners.map(|corner| stand(axis, corner)), uv))
        .collect()
}

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let state = read(&event.entity.nbt);
    let swing = if state.work.enabled {
        swing(event.draw.game_time() - state.since)
    } else {
        0.0
    };
    for (corners, uv) in faces(axis(host, event.state), swing) {
        event.draw.quad(SPRITE, corners, uv, 0x00FF_FFFF);
    }
}

/// A tick of a client's sprinkler at work.
pub fn spray(host: &mut dyn ClientHost, event: &mut BlockEntityClientTickEvent<'_>) {
    let state = read(&event.entity.nbt);
    let (Some(fluid), Some(keys)) = (state.tank.fluid_id(), DROPS.get()) else {
        return;
    };
    if !state.work.enabled {
        return;
    }
    let level = host.client_session().client_level();
    let Some(now) = level.and_then(|level| level.game_time(host)) else {
        return;
    };
    let options = ParticleOptions::simple(if fluid == WATER { keys.water } else { keys.xp });
    let setting = host.graphics_options().particles;
    // How a drop looks and falls is in the particle's own file.
    let axis = axis(host, event.state);
    for (from, speed) in drops(axis, now - state.since, setting, chance) {
        let at = std::array::from_fn(|i| f64::from(event.pos[i]) + from[i]);
        host.add_particle(&options, at, speed);
    }
}
