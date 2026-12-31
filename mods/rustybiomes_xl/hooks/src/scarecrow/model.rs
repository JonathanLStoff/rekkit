use super::ID;
use mod_api::*;
use std::sync::Arc;

pub const TEXTURE: &str = "rustybiomes_xl:textures/entity/scarecrow.png";
const SCALE: f32 = 1.25;
const TILT: f32 = 0.1;
const GROUND: f32 = 1.5;

struct Part {
    name: &'static str,
    tex: [i32; 2],
    origin: [f32; 3],
    size: [f32; 3],
    pivot: [f32; 3],
}

const PARTS: [Part; 4] = [
    Part {
        name: "leg",
        tex: [0, 16],
        origin: [-1.0, -29.0, -1.0],
        size: [2.0, 30.0, 2.0],
        pivot: [0.0, 23.0, 0.0],
    },
    Part {
        name: "body",
        tex: [0, 0],
        origin: [-4.0, -4.0, -4.0],
        size: [8.0, 8.0, 8.0],
        pivot: [0.0, 5.0, 0.0],
    },
    Part {
        name: "head",
        tex: [0, 52],
        origin: [-3.0, -6.0, -3.0],
        size: [6.0, 6.0, 6.0],
        pivot: [0.0, 1.0, 0.0],
    },
    Part {
        name: "arms",
        tex: [32, 0],
        origin: [-15.0, -1.0, -1.0],
        size: [31.0, 2.0, 2.0],
        pivot: [0.0, 3.0, 0.0],
    },
];

fn model() -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    for part in &PARTS {
        let cube = CubeListBuilder::create()
            .tex_offs(part.tex[0], part.tex[1])
            .add_box(part.origin, part.size);
        let [x, y, z] = part.pivot;
        mesh.add_or_replace_child(root, part.name, cube, PartPose::offset(x, y, z));
    }
    LayerDefinition::create(mesh, 128, 64).bake_root()
}

struct Stand {
    model: ModelPart,
}

impl EntityRenderer for Stand {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let mut model = self.model.clone();
        if let Some(arms) = model.get_child_mut("arms") {
            arms.z_rot = TILT;
        }
        draw.push();
        draw.rotate_about([0.0, 1.0, 0.0], 180.0 - entity.yaw, [0.0; 3]);
        draw.scale([SCALE; 3]);
        draw.scale([-1.0, -1.0, 1.0]);
        draw.translate([0.0, -GROUND, 0.0]);
        let drawn = draw.model_part(&model, TEXTURE, 0xFF_FFFF);
        draw.pop();
        if drawn {
            Ok(())
        } else {
            Err(format!("no texture {TEXTURE}"))
        }
    }
}

pub fn register_entity_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    event
        .renderers
        .register(ID.into(), Arc::new(Stand { model: model() }));
}
