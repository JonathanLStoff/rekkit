use super::cannon::{CANNON, Look};
use super::dummy::DUMMY;
use super::planes::WHITE;
use super::seen;
use mod_api::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

const BARREL: &str = "barrel";
const ROCK_TICKS: f32 = 10.0;
const FLICKER_TICKS: f32 = 2.0;

struct Part {
    name: &'static str,
    tex: [i32; 2],
    origin: [f32; 3],
    size: [f32; 3],
    grow: f32,
    pivot: [f32; 3],
}

const fn part(
    name: &'static str,
    tex: [i32; 2],
    origin: [f32; 3],
    size: [f32; 3],
    grow: f32,
    pivot: [f32; 3],
) -> Part {
    Part {
        name,
        tex,
        origin,
        size,
        grow,
        pivot,
    }
}

const CANNON_PARTS: [Part; 5] = [
    part(
        BARREL,
        [0, 14],
        [-4.0, 0.0, -16.0],
        [6.0, 6.0, 12.0],
        4.0,
        [0.0, 9.0, 1.0],
    ),
    part(
        "bottom",
        [0, 1],
        [0.0; 3],
        [12.0, 1.0, 12.0],
        1.0,
        [-7.0, -1.0, -5.0],
    ),
    part(
        "frame",
        [24, 19],
        [0.0; 3],
        [2.0, 2.0, 2.0],
        1.0,
        [-2.0, 2.0, 0.0],
    ),
    part(
        "seat_bottom",
        [6, 5],
        [0.0; 3],
        [10.0, 1.0, 8.0],
        1.0,
        [-6.0, 8.0, 8.0],
    ),
    part(
        "seat_frame",
        [36, 19],
        [0.0; 3],
        [2.0, 1.0, 12.0],
        1.0,
        [-2.0, 6.0, 0.0],
    ),
];

const DUMMY_PARTS: [Part; 6] = [
    part(
        "left_arm",
        [0, 24],
        [0.0; 3],
        [10.0, 4.0, 4.0],
        0.0,
        [6.0, 18.0, -2.0],
    ),
    part(
        "right_arm",
        [0, 24],
        [-10.0, 0.0, 0.0],
        [10.0, 4.0, 4.0],
        0.0,
        [-6.0, 18.0, -2.0],
    ),
    part(
        "body",
        [40, 0],
        [0.0; 3],
        [6.0, 8.0, 6.0],
        3.0,
        [-3.0, 11.0, -3.0],
    ),
    part(
        "inside",
        [40, 14],
        [0.0; 3],
        [6.0, 8.0, 6.0],
        2.0,
        [-3.0, 11.0, -3.0],
    ),
    part(
        "head",
        [0, 0],
        [-5.0, 0.0, -5.0],
        [6.0, 6.0, 6.0],
        2.0,
        [1.5, 25.0, 1.5],
    ),
    part(
        "stick",
        [24, 0],
        [0.0; 3],
        [4.0, 10.0, 4.0],
        0.0,
        [-2.0, 0.0, -2.0],
    ),
];

fn model(parts: &[Part]) -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    for part in parts {
        let cube = CubeListBuilder::create()
            .tex_offs(part.tex[0], part.tex[1])
            .add_box_with(part.origin, part.size, CubeDeformation::new(part.grow));
        let [x, y, z] = part.pivot;
        mesh.add_or_replace_child(root, part.name, cube, PartPose::offset(x, y, z));
    }
    LayerDefinition::create(mesh, 64, 32).bake_root()
}

struct Body {
    model: ModelPart,
    sprite: &'static str,
    calms: f32,
    lift: f32,
}

impl EntityRenderer for Body {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let look = Look::of(&seen::values(entity));
        let (yaw, pitch) = look.map_or((entity.yaw, entity.pitch), |look| {
            look.turned(entity.partial)
        });
        let look = look.unwrap_or_default();
        let since = draw.game_time().saturating_sub(look.hit_at) as f32 + entity.partial;
        let left = (ROCK_TICKS - since).clamp(0.0, ROCK_TICKS);
        let damage = (look.damage as f32 - since * self.calms).max(0.0);
        let rock = left.sin() * left * damage / 50.0 * look.rock_side as f32;

        let mut model = self.model.clone();
        if let Some(barrel) = model.get_child_mut(BARREL) {
            barrel.x_rot = (-pitch / 120.0).max(-0.25);
        }
        let turn = |draw: &mut dyn BlockEntityDrawContext, axis, degrees| {
            draw.rotate_about(axis, degrees, [0.0; 3]);
        };
        draw.push();
        draw.translate([0.0, self.lift, 0.0]);
        turn(draw, [0.0, 1.0, 0.0], 180.0 - yaw);
        turn(draw, [0.0, 0.0, 1.0], rock);
        turn(draw, [0.0, 1.0, 0.0], 180.0);
        let bright = look.powered && flickers(entity.id, entity.age);
        draw.set_shade(!bright);
        let drawn = draw.model_part(&model, self.sprite, WHITE);
        draw.set_shade(true);
        draw.pop();
        if drawn {
            Ok(())
        } else {
            Err(format!("no texture {}", self.sprite))
        }
    }
}

fn flickers(id: u32, age: f32) -> bool {
    let mut hasher = DefaultHasher::new();
    (id, (age / FLICKER_TICKS) as u64).hash(&mut hasher);
    hasher.finish() & 1 == 1
}

pub fn register_renderers(event: &mut RegisterEntityRenderersEvent<'_>) {
    let cannon = Body {
        model: model(&CANNON_PARTS),
        sprite: "ferris_weaponry:entity/cannon",
        calms: 0.5,
        lift: 0.1,
    };
    let dummy = Body {
        model: model(&DUMMY_PARTS),
        sprite: "ferris_weaponry:entity/dummy",
        calms: 1.0,
        lift: 0.01,
    };
    event.renderers.register(CANNON.into(), Arc::new(cannon));
    event.renderers.register(DUMMY.into(), Arc::new(dummy));
}
