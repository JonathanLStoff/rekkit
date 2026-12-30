//! Shimmerleaf and cinderpearl in the game: where they stand, when they go, and their wisps, smoke and flames.

use std::sync::{Mutex, OnceLock};

use super::held::{self, Queue};
use crate::glue::client::{particle_light, particles};
use mod_api::*;
use tc::magical_flowers::{Flower, WISP_SIZE, stays, wisp_color, wisp_life};

/// How far a wisp is seen.
const SIGHT: f64 = 50.0;

/// What the client's display tick needs, for it is asked about every block near the player.
struct Shown {
    flowers: [(BlockKey, Flower); 2],
    smoke_and_flame: [ParticleKey; 2],
}

static SHOWN: OnceLock<Shown> = OnceLock::new();

/// The flowers a random tick found without light or soil. That hook cannot drop them, so the level's tick does.
static WITHERED: Mutex<Queue<Flower>> = Mutex::new(Queue::new());

pub fn register(r: &mut dyn Registrar) {
    let flowers = Flower::ALL.map(|flower| (r.block_key(flower.id()), flower));
    for (block, flower) in flowers {
        let soils = flower
            .soils()
            .iter()
            .map(|soil| r.block_key(soil))
            .collect();
        r.block_part(block, Plant { flower, soils });
    }
    let smoke_and_flame = ["minecraft:smoke", "minecraft:flame"].map(|id| r.particle_key(id));
    let _ = SHOWN.set(Shown {
        flowers,
        smoke_and_flame,
    });
}

/// `block_animate_tick`: a shimmerleaf's wisp, a cinderpearl's smoke and flame.
pub fn animate(host: &mut dyn ClientHost, event: &BlockAnimateTickEvent<'_>) {
    let Some(shown) = SHOWN.get() else {
        return;
    };
    let block = event.state.block();
    let Some((_, flower)) = shown.flowers.iter().find(|(key, _)| *key == block) else {
        return;
    };
    if particles::below(flower.display_odds()) != 0 {
        return;
    }
    let at = flower.particle_at(event.pos, particles::draws());
    match flower {
        Flower::Shimmerleaf => wisp(host, at),
        Flower::Cinderpearl => {
            for particle in shown.smoke_and_flame {
                host.add_particle(&ParticleOptions::simple(particle), at, [0.0; 3]);
            }
        }
    }
}

/// A wisp that hangs still, where those of `particle_light` sink.
fn wisp(host: &mut dyn ClientHost, at: [f64; 3]) {
    if !particles::in_sight(host, at, SIGHT) {
        return;
    }
    let [scale, life] = particles::draws();
    let data = [
        particle_light::pack(wisp_color(particles::draws())),
        0.5 * particles::base_scale(scale) * WISP_SIZE,
        0.0,
        wisp_life(life) as f32,
    ];
    particles::add(host, particles::WISP, data, at, [0.0; 3]);
}

/// The server stopped.
pub fn stopped() {
    held::lock(&WITHERED).clear();
}

/// `level_tick_post` on a server: the withered flowers fall off with their drops.
pub fn tick(host: &mut dyn ServerHost) {
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    for (pos, flower) in held::take(host, level, &WITHERED) {
        let block = level.block(host, pos);
        if block.is_none_or(|block| block.id(host) != flower.id()) {
            continue;
        }
        if let Err(error) = level.destroy_block(host, pos, true, None, false) {
            log::warn!("the flower at {pos:?} did not fall off: {error:?}");
        }
    }
}

struct Plant {
    flower: Flower,
    soils: Vec<BlockKey>,
}

impl Plant {
    /// Whether the block under `pos` is its soil; `None` where it is not loaded.
    fn on_soil(&self, level: &(impl LevelHost + ?Sized), [x, y, z]: [i32; 3]) -> Option<bool> {
        let below = [x, y - 1, z];
        if !level.is_loaded(below) {
            return None;
        }
        Some(self.soils.contains(&level.block_state(below)?.block()))
    }

    /// Whether the one at `pos` has lost its soil or its light.
    fn withers(&self, level: &(impl LevelHost + ?Sized), pos: [i32; 3]) -> bool {
        self.on_soil(level, pos).is_some_and(|on_soil| {
            let light = level.raw_brightness(pos, 0);
            !stays(on_soil, light, level.can_see_sky(pos) != Some(false))
        })
    }
}

#[mod_api::horizon_part]
impl BlockPart for Plant {
    fn may_place_on(&self, _: &dyn LevelHost, event: &mut MayPlaceOnEvent) -> Option<bool> {
        Some(self.soils.contains(&event.ground.block()))
    }

    fn may_place_on_v2(&self, _: &dyn WorldgenHost, event: &mut MayPlaceOnV2Event) -> Option<bool> {
        Some(self.soils.contains(&event.ground.block()))
    }

    /// Planting asks only for the soil, on both sides.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let BlockPos { x, y, z } = event.pos;
        self.on_soil(level, [x, y, z])
    }

    /// Air makes the game break the flower with its drops.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let BlockPos { x, y, z } = event.pos;
        // Asked before it is in the world too: `can_survive` answers for that.
        let placed = level.block_state([x, y, z])?;
        if placed.block() != event.state.block() || !self.withers(level, [x, y, z]) {
            return None;
        }
        level.block_state_id("minecraft:air")
    }

    fn random_tick(&self, level: &mut dyn LevelWriteHost, event: &mut RandomTickEvent) -> Flow {
        let BlockPos { x, y, z } = event.pos;
        if self.withers(level, [x, y, z]) {
            let dimension = event.dimension.key().id();
            held::lock(&WITHERED).push(dimension, [x, y, z], self.flower);
        }
        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flower_waits_for_the_part_that_holds_it() {
        held::tests::each_part_works_its_own(&WITHERED, || Flower::Shimmerleaf);
    }
}
