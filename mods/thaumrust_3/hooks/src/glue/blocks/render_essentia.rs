//! Draws the crucible's water, the warded jar with its essentia, the essentia in the arcane alembic, and the brain
//! in a jar. How they look at a moment is in `tc::render::essentia`; froth and bubbles are particles (`super::crucible`).
//!
//! The jars wobble, so they are drawn whole here: their still block models are for the items and the particles.

use super::brain_jar::LOOKS;
use super::warded_jar::WOBBLES;
use mod_api::*;
use rekkit_hooks::machine;
use std::sync::{LazyLock, Once, OnceLock};
use tc::alembic::{self, Alembic};
use tc::crucible::Crucible;
use tc::render::devices::Cuboid;
use tc::render::essentia::{
    ALEMBIC_LIGHT, BRAIN, BRAIN_SCALE, BRAIN_SHEET, BRINE, CEREBELLUM, GLASS, JAR_SHEET, LID, STEM,
    STEM_TURN, alembic_liquid, brain_shift, brain_turn, jar_at, liquid, liquid_light, water_height,
    water_surface,
};
use tc::warded_jar::Jar;
use tc::{brain_jar, crucible, warded_jar};

const JAR: &str = "thaumrust_3:block/jar";
const JAR_BRINE: &str = "thaumrust_3:block/jarbrine";
const JAR_BRAIN: &str = "thaumrust_3:block/brain2";
/// What the essentia is drawn with, the first that is loaded. Both are grey and take its colour.
const LIQUIDS: [&str; 2] = ["thaumrust_3:block/jar_liquid", "block/water_still"];
const WHITE: u32 = 0xFF_FFFF;

static WATER: OnceLock<FluidKey> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    // The same key each time.
    let _ = WATER.set(r.fluid_key("minecraft:water"));
    let block = r.block_key(crucible::BLOCK);
    r.block_entity_part_on_block(block, CrucibleLook);

    let block = r.block_key(alembic::BLOCK);
    r.block_entity_part_on_block(block, AlembicLook);

    let block = r.block_key(warded_jar::BLOCK);
    r.block_part(block, StillModel);
    r.block_entity_part_on_block(block, EssentiaLook);

    let block = r.block_key(brain_jar::BLOCK);
    r.block_part(block, StillModel);
    r.block_entity_part_on_block(block, BrainLook);
}

/// Leaves a block's model out of the world, for one that is drawn whole as a block entity.
pub(super) struct StillModel;

#[mod_api::horizon_part]
impl BlockPart for StillModel {
    fn block_render_visibility(&self, _: &dyn ClientHost, event: &mut BlockRenderVisibilityEvent) {
        event.hidden = true;
    }
}

// The crucible.

struct CrucibleLook;

#[mod_api::horizon_part]
impl BlockPart for CrucibleLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for CrucibleLook {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        static REFUSED: Once = Once::new();

        let crucible: Crucible = machine::load(&event.entity.nbt).unwrap_or_default();
        let Some((height, water)) = water_height(&crucible).zip(WATER.get()) else {
            return;
        };
        let stack = FluidStack::new(*water, crucible::CAPACITY_MB);
        let options = FluidBoxOptions::new(false, 0.0);
        let drawn = event.draw.fluid_box(&stack, water_surface(height), options);
        if let Err(error) = drawn {
            REFUSED.call_once(|| log::error!("no water is drawn in crucibles: {error:?}"));
        }
    }
}

// Essentia.

/// Draws a box of essentia between two corners in texels, all its sides as bright.
fn essentia(
    draw: &mut dyn BlockEntityDrawContext,
    ([from, to], colour): ([[f32; 3]; 2], u32),
    light: u32,
) {
    let around = draw.light();
    draw.set_light(light);
    draw.set_shade(false);
    for sprite in LIQUIDS {
        if draw.cube(from, to, [Some(CubeFace::new(sprite)); 6], colour) {
            break;
        }
    }
    draw.set_shade(true);
    draw.set_light(around);
}

/// The alembic itself is its block model.
struct AlembicLook;

#[mod_api::horizon_part]
impl BlockPart for AlembicLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for AlembicLook {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let held: Alembic = machine::load(&event.entity.nbt).unwrap_or_default();
        if let Some(liquid) = alembic_liquid(&held) {
            essentia(&mut *event.draw, liquid, ALEMBIC_LIGHT);
        }
    }
}

// The jars.

fn model(sheet: [u32; 2], parts: &[(&str, Cuboid)]) -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    for (name, part) in parts {
        let [u, v] = part.sheet;
        let cube = CubeListBuilder::create().tex_offs(u, v);
        let cube = cube.add_box(part.origin, part.size);
        let [x, y, z] = part.pivot;
        mesh.add_or_replace_child(root, name, cube, PartPose::offset(x, y, z));
    }
    LayerDefinition::create(mesh, sheet[0], sheet[1]).bake_root()
}

struct Models {
    lid: ModelPart,
    glass: ModelPart,
    brine: ModelPart,
    brain: ModelPart,
}

static MODELS: LazyLock<Models> = LazyLock::new(|| {
    let mut brain = model(
        BRAIN_SHEET,
        &[("brain", BRAIN), ("cerebellum", CEREBELLUM), ("stem", STEM)],
    );
    if let Some(stem) = brain.get_child_mut("stem") {
        stem.x_rot = STEM_TURN;
    }
    Models {
        lid: model(JAR_SHEET, &[("lid", LID)]),
        glass: model(JAR_SHEET, &[("glass", GLASS)]),
        brine: model(JAR_SHEET, &[("brine", BRINE)]),
        brain,
    }
});

/// Half a turn about x: into the frame of the jar's model, whose y points down, and out of it.
fn flip(draw: &mut dyn BlockEntityDrawContext) {
    draw.rotate_about([1.0, 0.0, 0.0], 180.0, [0.0; 3]);
}

/// Draws a jar tilted by `wobble` degrees around what `inside` draws in the frame of its model. The glass comes
/// last, since one sees through it.
fn jar(
    draw: &mut dyn BlockEntityDrawContext,
    wobble: [f32; 2],
    inside: impl FnOnce(&mut dyn BlockEntityDrawContext),
) {
    draw.translate(jar_at(wobble));
    flip(draw);
    draw.rotate_about([0.0, 0.0, 1.0], wobble[0], [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], wobble[1], [0.0; 3]);
    draw.push();
    inside(draw);
    draw.pop();
    draw.model_part(&MODELS.lid, JAR, WHITE);
    draw.model_part(&MODELS.glass, JAR, WHITE);
}

struct EssentiaLook;

#[mod_api::horizon_part]
impl BlockPart for EssentiaLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for EssentiaLook {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let held: Jar = machine::load(&event.entity.nbt).unwrap_or_default();
        jar(&mut *event.draw, WOBBLES.get(event.pos), |draw| {
            let Some(liquid) = liquid(&held) else {
                return;
            };
            flip(draw);
            draw.translate([-0.5, 0.0, -0.5]);
            let light = liquid_light(draw.light());
            essentia(draw, liquid, light);
        });
    }
}

struct BrainLook;

#[mod_api::horizon_part]
impl BlockPart for BrainLook {}

#[mod_api::horizon_part]
impl BlockEntityPart for BrainLook {
    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let look = LOOKS.get(&event.pos);
        jar(&mut *event.draw, look.wobble(), |draw| {
            draw.push();
            draw.translate([0.0, brain_shift(draw.animation_time()), 0.0]);
            let turn = brain_turn(look.turn(draw.partial()));
            draw.rotate_about([0.0, 1.0, 0.0], turn, [0.0; 3]);
            draw.scale([BRAIN_SCALE; 3]);
            draw.model_part(&MODELS.brain, JAR_BRAIN, WHITE);
            draw.pop();
            draw.model_part(&MODELS.brine, JAR_BRINE, WHITE);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brain_has_all_its_parts_and_a_slanted_stem() {
        let mut brain = MODELS.brain.clone();
        for (name, turn) in [("brain", 0.0), ("cerebellum", 0.0), ("stem", STEM_TURN)] {
            let part = brain.get_child_mut(name);
            assert_eq!(part.map(|part| part.x_rot), Some(turn), "{name}");
        }
    }
}
