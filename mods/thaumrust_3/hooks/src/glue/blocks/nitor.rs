//! Nitor in the game: its wisps, every client tick, and its sparkles, in the client's display tick.

use std::sync::OnceLock;

use mod_api::*;
use tc::nitor::{
    BLOCK, SPARKLE_FRAME_TICKS, SPARKLE_GRAVITY, SPARKLE_SIZE, WISPS, middle, sparkle_velocity,
};

use crate::glue::client::particle_light::{self, Swell, pack};
use crate::glue::client::particles::{self, SPARKLE};

static KEY: OnceLock<BlockKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEY.set(r.block_key(BLOCK));
    let entity = r.block_entity_type("nitor").blocks(&["nitor"]).build();
    if let Err(error) = r.block_entity_part(&entity, Nitor) {
        log::error!("nitor: {error:?}");
    }
}

/// `block_animate_tick`: a white sparkle flies off the flame the client picked.
pub fn animate(host: &mut dyn ClientHost, event: &BlockAnimateTickEvent<'_>) {
    if KEY.get() != Some(&event.state.block()) {
        return;
    }
    let [scale, r, g, b, ways @ ..]: [f32; 10] = particles::draws();
    let [x0, x1, y0, y1, z0, z1] = ways;
    let data = [
        pack([r, g, b].map(|draw| 0.8 + draw * 0.2)),
        0.1 * particles::base_scale(scale) * SPARKLE_SIZE,
        SPARKLE_GRAVITY,
        SPARKLE_FRAME_TICKS as f32,
    ];
    let velocity = sparkle_velocity([[x0, x1], [y0, y1], [z0, z1]]);
    particles::add(host, SPARKLE, data, middle(event.pos), velocity);
}

struct Nitor;

#[mod_api::horizon_part]
impl BlockPart for Nitor {}

#[mod_api::horizon_part]
impl BlockEntityPart for Nitor {
    fn block_entity_client_ticks(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityClientTicksEvent<'_>,
    ) {
        event.ticks = true;
    }

    fn block_entity_client_tick(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BlockEntityClientTickEvent<'_>,
    ) {
        for wisp in WISPS {
            if particles::below(wisp.one_in) == 0 {
                particle_light::wisp(
                    host,
                    middle(event.pos),
                    Some(wisp.target(event.pos, particles::draws())),
                    wisp.size,
                    wisp.color,
                    Swell::Shrinks,
                    wisp.gravity,
                );
            }
        }
    }
}
