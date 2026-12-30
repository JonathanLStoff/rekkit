//! Draws flux goo in the world with a sloping surface, as part of the chunks' own meshes.
//!
//! A block's model cannot depend on the blocks beside it, so the eight flat models are left out of the world.
//! They remain for the item, for what is drawn without a world, and if the surface cannot be drawn.

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use tc::flux_goo::{BLOCK, LAYERS, layers};
use tc::render::flux_goo::{Cell, SPRITE, faces};

struct Keys {
    goo: BlockKey,
    clay: BlockKey,
    ice: [BlockKey; 2],
}

static KEYS: OnceLock<Keys> = OnceLock::new();
/// Every block state that is not `Cell::Open`. The workers that mesh cannot ask the game for it.
static CELLS: OnceLock<HashMap<BlockState, Cell>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let goo = r.block_key(BLOCK);
    let clay = r.block_key("minecraft:clay");
    let ice = ["minecraft:ice", "minecraft:frosted_ice"].map(|id| r.block_key(id));
    let _ = KEYS.set(Keys { goo, clay, ice });
    r.block_part(goo, FlatModels);
}

/// `add_section_geometry`.
pub fn surface(event: &mut AddSectionGeometryEvent<'_>) {
    event.renderers.register(Arc::new(Surface));
}

fn read_cells(host: &dyn ClientHost, keys: &Keys) -> HashMap<BlockState, Cell> {
    let states = host.block_states();
    let mut cells = HashMap::new();
    for block in host.block_keys() {
        let Some(range) = states.states_of(block) else {
            continue;
        };
        for state in range.iter() {
            let cell = if block == keys.goo {
                let named = state.property(&states, LAYERS).ok().flatten();
                Cell::Goo(layers(named))
            } else if block == keys.clay {
                Cell::Goo(1)
            } else if keys.ice.contains(&block) {
                Cell::Ice
            } else if states.is_solid_render(state) == Some(true) {
                Cell::Opaque
            } else {
                continue;
            };
            cells.insert(state, cell);
        }
    }
    cells
}

struct FlatModels;

#[mod_api::horizon_part]
impl BlockPart for FlatModels {
    /// Asked when the client joins a world, before it meshes anything.
    fn block_render_visibility(
        &self,
        host: &dyn ClientHost,
        event: &mut BlockRenderVisibilityEvent,
    ) {
        let Some(keys) = KEYS.get() else {
            return;
        };
        let cells = CELLS.get_or_init(|| read_cells(host, keys));
        event.hidden |= cells.contains_key(&event.state);
    }
}

struct Surface;

impl SectionGeometry for Surface {
    fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext) {
        let (Some(keys), Some(cells)) = (KEYS.get(), CELLS.get()) else {
            return;
        };
        for index in 0..4096 {
            let inside = [index & 15, index >> 8, (index >> 4) & 15];
            let at = |offset: [i32; 3]| -> [i32; 3] {
                std::array::from_fn(|i| origin[i] + inside[i] + offset[i])
            };
            let level = context.level();
            if level.block_state(at([0, 0, 0])).block() != keys.goo {
                continue;
            }
            let faces = faces(|offset| {
                let state = level.block_state(at(offset));
                cells.get(&state).copied().unwrap_or(Cell::Open)
            });
            for face in faces {
                let light = [LightLayer::Sky, LightLayer::Block].map(|layer| {
                    let light = context.level().brightness(layer, at(face.lit_by));
                    light.clamp(0, 15) as u8
                });
                let quad = SectionQuad {
                    positions: face
                        .corners
                        .map(|corner| std::array::from_fn(|i| inside[i] as f32 + corner[i])),
                    uvs: face.uvs,
                    color: face.color(),
                    light,
                    translucent: true,
                };
                // Refused once, all of the section's are, and the engine has said why.
                if !context.add(SPRITE, quad) {
                    return;
                }
            }
        }
    }
}
