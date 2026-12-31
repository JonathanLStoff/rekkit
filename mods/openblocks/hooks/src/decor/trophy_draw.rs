//! How a trophy looks: the game's own model of the mob, on its stand. A block draws the baked
//! model; an item can only show model files, which `trophy_item_models` writes from the same draw.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use mod_api::*;
use ox::decor::donation_station::turn;
use ox::decor::trophy_draw::{GROUND, Layer, Mob, Pose, STAND, mob};
use ox::decor::trophy_kinds::Trophy;

use super::trophy::{TROPHY, is_known, kind_of, read};

const WHITE: u32 = 0x00FF_FFFF;
/// The slime's clear outside, as its item shows it.
const CLEAR: &str = "openblocks:item/trophy/slime_outside";
/// The way the mobs of the items look.
const ITEMS_FACE: &str = "east";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let blocks =
        ["minecraft:red_mushroom", "minecraft:carved_pumpkin"].map(|id| (id, r.block_key(id)));
    let block = r.block_key(TROPHY);
    r.block_entity_part_on_block(block, Look { blocks });
}

pub fn standalone_models(event: &mut StandaloneModelsEvent<'_>) {
    event.models.push(CLEAR.into());
}

pub fn register_item_models(event: &mut RegisterItemModelsEvent<'_>) {
    event.models.push(TROPHY.into());
}

/// The stand, and on it the mob whose name the item has.
pub fn item_model_update(event: &mut ItemModelUpdateEvent<'_>) {
    if event.kind != TROPHY {
        return;
    }
    event.models.push("stand".into());
    if let Some(kind) = kind_of(event.stack) {
        event.models.push(kind.name().into());
        if mob(kind).clear.is_some() {
            event.models.push("outside".into());
        }
    }
}

/// The mobs' models, each in its pose, by the name of the layer; None for one the game has not.
type Models = HashMap<&'static str, Option<Arc<ModelPart>>>;

static MODELS: LazyLock<Mutex<Models>> = LazyLock::new(Mutex::default);

fn model(host: &dyn ClientHost, layer: &Layer, poses: &[Pose]) -> Option<Arc<ModelPart>> {
    let mut models = MODELS.lock().unwrap_or_else(PoisonError::into_inner);
    let bake = || {
        let mut model = host.bake_layer(layer.model);
        match &mut model {
            Some(model) => pose(model, poses),
            None => log::error!("{TROPHY}: the game has no model {}", layer.model),
        }
        model.map(Arc::new)
    };
    models.entry(layer.model).or_insert_with(bake).clone()
}

fn pose(model: &mut ModelPart, poses: &[Pose]) {
    for pose in poses {
        let part = pose
            .part
            .split('/')
            .try_fold(&mut *model, |part, name| part.get_child_mut(name));
        let Some(part) = part else {
            log::error!("{TROPHY}: a mob has no {}", pose.part);
            continue;
        };
        let [x, y, z] = pose.moved;
        part.set_pos(part.x + x, part.y + y, part.z + z);
        let [x, y, z] = pose.turned;
        part.set_rotation(x, y, z);
    }
}

/// Where the parts of a drawing come from.
trait Source {
    fn model(&self, layer: &Layer, poses: &[Pose]) -> Option<Arc<ModelPart>>;
    fn block(&self, draw: &mut dyn BlockEntityDrawContext, id: &str);
}

/// Runs `then` in the frame of the mob's model.
fn standing(
    draw: &mut dyn BlockEntityDrawContext,
    kind: Trophy,
    facing: &str,
    then: impl FnOnce(&mut dyn BlockEntityDrawContext, &Mob),
) {
    let mob = mob(kind);
    draw.push();
    draw.translate([0.5, STAND + kind.lift(), 0.5]);
    // The piggy's turn is for a world upside down.
    draw.rotate_about([0.0, 1.0, 0.0], -turn(facing), [0.0; 3]);
    draw.scale([kind.scale(); 3]);
    draw.translate([0.0, mob.lift, 0.0]);
    draw.scale([mob.size, -mob.size, -mob.size]);
    draw.translate([0.0, -GROUND, 0.0]);
    then(draw, &mob);
    draw.pop();
}

fn draw_mob(
    source: &dyn Source,
    draw: &mut dyn BlockEntityDrawContext,
    kind: Trophy,
    facing: &str,
) {
    standing(draw, kind, facing, |draw, mob| {
        for layer in mob.layers {
            if let Some(model) = source.model(layer, mob.poses) {
                draw.unlit(layer.glows);
                draw.model_part(&model, layer.sprite, WHITE);
            }
        }
        draw.unlit(false);
        for worn in mob.worn {
            draw.push();
            for &(by, degrees) in worn.steps {
                draw.translate(by);
                draw.rotate_about([0.0, 1.0, 0.0], degrees, [0.0; 3]);
            }
            // The model's frame is upside down, a block's is not.
            draw.scale([-worn.size, -worn.size, worn.size]);
            draw.translate([-0.5; 3]);
            source.block(draw, worn.block);
            draw.pop();
        }
    });
}

struct Look {
    blocks: [(&'static str, BlockKey); 2],
}

struct Game<'a> {
    host: &'a dyn ClientHost,
    look: &'a Look,
}

impl Source for Game<'_> {
    fn model(&self, layer: &Layer, poses: &[Pose]) -> Option<Arc<ModelPart>> {
        model(self.host, layer, poses)
    }

    fn block(&self, draw: &mut dyn BlockEntityDrawContext, id: &str) {
        if let Some((_, key)) = self.look.blocks.iter().find(|(name, _)| *name == id) {
            draw.block(*key, &[]);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Look {}

#[mod_api::horizon_part]
impl BlockEntityPart for Look {
    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if !is_known(&event.entity.nbt) {
            return;
        }
        let kind = read(&event.entity.nbt).kind;
        let state = host.block_state_string(event.state).unwrap_or_default();
        let facing = state
            .split_once("facing=")
            .map_or("", |(_, rest)| rest.split([',', ']']).next().unwrap_or(""));
        let draw = &mut *event.draw;
        draw_mob(&Game { host, look: self }, draw, kind, facing);
        if mob(kind).clear.is_some() {
            draw.push();
            let from_item = turn(ITEMS_FACE) - turn(facing);
            draw.rotate_about([0.0, 1.0, 0.0], from_item, [0.5; 3]);
            draw_clear(host, draw);
            draw.pop();
        }
        // Nothing of it moves.
        draw.keep();
    }

    /// A zombie's arms and a spider's legs reach out of the block.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-0.5, 0.0, -0.5, 1.5, 1.5, 1.5];
    }
}

/// A model part is never see-through, a model file with the terrain's materials is.
fn draw_clear(host: &dyn ClientHost, draw: &mut dyn BlockEntityDrawContext) {
    let model = Identifier::parse(CLEAR).map(|id| host.render_assets().model(&id));
    let Ok(Ok(model)) = model else {
        log::error!("{TROPHY}: there is no model {CLEAR}");
        return;
    };
    let options = TerrainModelOptions::default().with_shade(TerrainShade::Entity);
    if let Err(error) = draw.terrain_model(model, options) {
        log::error!("{TROPHY}: {CLEAR}: {error:?}");
    }
}

#[cfg(test)]
#[path = "trophy_item_models.rs"]
mod item_models;
