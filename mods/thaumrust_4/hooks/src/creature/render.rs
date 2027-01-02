use super::wisp;
use super::{
    BRAINY, CULTIST_CLERIC, CULTIST_KNIGHT, FIRE_BAT, GIANT, GUARDIAN, MIND_SPIDER, PECH, PREFIX,
    TAINT_CHICKEN, TAINT_COW, TAINT_PIG, TAINT_SHEEP, TAINT_SPIDER, TAINT_SWARM, TAINTACLE,
    THAUMIC_SLIME, WISP,
};
use mod_api::*;
use std::sync::Arc;

const HUMAN_TEX: [f32; 2] = [64.0, 64.0];
const BAT_TEX: [f32; 2] = [64.0, 64.0];
const QUAD_TEX: [f32; 2] = [64.0, 64.0];
const BALL_TEX: [f32; 2] = [16.0, 16.0];
const PI: f32 = std::f32::consts::PI;
const SPIN: f32 = 0.1;
const FLAP: f32 = 0.6;
const FLAP_REACH: f32 = 0.8;

#[derive(Clone, Copy)]
enum Move {
    Still,
    Head,
    Swing(f32, f32),
    Flap(f32),
    Spin(usize),
}

struct Part {
    pivot: [f32; 3],
    origin: [f32; 3],
    size: [f32; 3],
    tex: [f32; 2],
    motion: Move,
}

const fn part(
    pivot: [f32; 3],
    origin: [f32; 3],
    size: [f32; 3],
    tex: [f32; 2],
    motion: Move,
) -> Part {
    Part {
        pivot,
        origin,
        size,
        tex,
        motion,
    }
}

const TENT_TEX: [f32; 2] = [64.0, 64.0];

const TENTACLE: &[Part] = &[
    part(
        [0.0, 0.0, 0.0],
        [-4.0, 0.0, -4.0],
        [8.0, 16.0, 8.0],
        [0.0, 0.0],
        Move::Still,
    ),
    part(
        [0.0, 16.0, 0.0],
        [-3.0, 0.0, -3.0],
        [6.0, 16.0, 6.0],
        [32.0, 24.0],
        Move::Still,
    ),
    part(
        [0.0, 32.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 16.0, 4.0],
        [32.0, 0.0],
        Move::Still,
    ),
];

const HUMAN: &[Part] = &[
    part(
        [0.0, 24.0, 0.0],
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        [0.0, 0.0],
        Move::Head,
    ),
    part(
        [0.0, 24.0, 0.0],
        [-4.0, 0.0, -2.0],
        [8.0, 12.0, 4.0],
        [16.0, 16.0],
        Move::Still,
    ),
    part(
        [-5.0, 22.0, 0.0],
        [-3.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [40.0, 16.0],
        Move::Swing(0.0, 2.0),
    ),
    part(
        [5.0, 22.0, 0.0],
        [-1.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [32.0, 48.0],
        Move::Swing(PI, 2.0),
    ),
    part(
        [-1.9, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 16.0],
        Move::Swing(PI, 1.4),
    ),
    part(
        [1.9, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [16.0, 48.0],
        Move::Swing(0.0, 1.4),
    ),
];

const BAT: &[Part] = &[
    part(
        [0.0, 12.0, 0.0],
        [-2.0, -4.0, -2.0],
        [4.0, 6.0, 4.0],
        [0.0, 0.0],
        Move::Still,
    ),
    part(
        [-1.0, 12.0, 0.0],
        [-7.0, -4.0, 0.0],
        [6.0, 8.0, 1.0],
        [24.0, 0.0],
        Move::Flap(1.0),
    ),
    part(
        [1.0, 12.0, 0.0],
        [1.0, -4.0, 0.0],
        [6.0, 8.0, 1.0],
        [24.0, 16.0],
        Move::Flap(-1.0),
    ),
];

const QUAD: &[Part] = &[
    part(
        [0.0, 14.0, 0.0],
        [-4.0, -4.0, -16.0],
        [8.0, 8.0, 8.0],
        [0.0, 0.0],
        Move::Head,
    ),
    part(
        [0.0, 8.0, 0.0],
        [-4.0, -4.0, -8.0],
        [8.0, 8.0, 16.0],
        [0.0, 32.0],
        Move::Still,
    ),
    part(
        [-2.0, 8.0, -6.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [32.0, 0.0],
        Move::Swing(0.0, 1.4),
    ),
    part(
        [2.0, 8.0, -6.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [32.0, 16.0],
        Move::Swing(PI, 1.4),
    ),
    part(
        [-2.0, 8.0, 6.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [48.0, 0.0],
        Move::Swing(PI, 1.4),
    ),
    part(
        [2.0, 8.0, 6.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [48.0, 16.0],
        Move::Swing(0.0, 1.4),
    ),
];

const BALL: &[Part] = &[part(
    [0.0, 8.0, 0.0],
    [-3.0, -3.0, -3.0],
    [6.0, 6.0, 6.0],
    [0.0, 0.0],
    Move::Spin(1),
)];

pub struct Body {
    sprite: String,
    texture: [f32; 2],
    parts: &'static [Part],
    tinted: bool,
}

impl EntityRenderer for Body {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        if let Some(living) = &entity.living {
            draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
            if living.death_time > 0.0 {
                let fallen = (living.death_time - 1.0).max(0.0) / 20.0 * 1.6;
                let roll = -90.0 * fallen.sqrt().min(1.0);
                draw.rotate_about([0.0, 0.0, 1.0], roll, [0.0; 3]);
            }
        }
        self.draw_parts(entity, draw);
        Ok(())
    }
}

impl Body {
    fn draw_parts(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) {
        let red = entity.living.is_some_and(|living| living.has_red_overlay);
        let tint = if self.tinted {
            wisp::colour(entity.id)
        } else if red {
            0xFFB3B3
        } else {
            0xFFFFFF
        };
        for part in self.parts {
            let mut angles = [0.0f32; 3];
            match (part.motion, &entity.living) {
                (Move::Spin(axis), _) => angles[axis] = entity.age * SPIN,
                (Move::Head, Some(living)) => {
                    angles[0] = living.x_rot.to_radians();
                    angles[1] = living.y_rot.to_radians();
                }
                (Move::Swing(phase, reach), Some(living)) => {
                    angles[0] = (living.walk_animation_pos * 0.6662 + phase).cos()
                        * reach
                        * living.walk_animation_speed;
                }
                (Move::Flap(sign), _) => {
                    angles[2] = sign * (entity.age * FLAP).sin() * FLAP_REACH;
                }
                _ => {}
            }
            let [x, y, z] = part.pivot;
            let [ox, oy, oz] = part.origin;
            let [w, h, d] = part.size;
            draw.push();
            draw.translate([-x / 16.0, 1.5 - y / 16.0, z / 16.0]);
            draw.rotate_about([0.0, 0.0, 1.0], angles[2].to_degrees(), [0.0; 3]);
            draw.rotate_about([0.0, 1.0, 0.0], -angles[1].to_degrees(), [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], -angles[0].to_degrees(), [0.0; 3]);
            let _ = draw.cube(
                [-(ox + w), -(oy + h), oz],
                [-ox, -oy, oz + d],
                faces(&self.sprite, self.texture, part),
                tint,
            );
            draw.pop();
        }
    }
}

fn faces<'a>(sprite: &'a str, texture: [f32; 2], part: &Part) -> [Option<CubeFace<'a>>; 6] {
    let [x, y] = part.tex;
    let [w, h, d] = part.size;
    let uv = |u0: f32, v0: f32, u: f32, v: f32| {
        Some(CubeFace::new(sprite).with_uv([
            u0 * 16.0 / texture[0],
            v0 * 16.0 / texture[1],
            (u0 + u) * 16.0 / texture[0],
            (v0 + v) * 16.0 / texture[1],
        ]))
    };
    [
        uv(x + d + w, y, w, d),
        uv(x + d, y, w, d),
        uv(x + d, y + d, w, h),
        uv(x + 2.0 * d + w, y + d, w, h),
        uv(x, y + d, d, h),
        uv(x + d + w, y + d, d, h),
    ]
}

pub fn register(event: &mut RegisterEntityRenderersEvent<'_>) {
    let kinds = [
        (BRAINY, HUMAN_TEX, HUMAN, false),
        (GIANT, HUMAN_TEX, HUMAN, false),
        (FIRE_BAT, BAT_TEX, BAT, false),
        (WISP, BALL_TEX, BALL, true),
        (PECH, HUMAN_TEX, HUMAN, false),
        (CULTIST_KNIGHT, HUMAN_TEX, HUMAN, false),
        (CULTIST_CLERIC, HUMAN_TEX, HUMAN, false),
        (GUARDIAN, HUMAN_TEX, HUMAN, false),
        (TAINTACLE, TENT_TEX, TENTACLE, false),
        (TAINT_CHICKEN, QUAD_TEX, QUAD, false),
        (TAINT_COW, QUAD_TEX, QUAD, false),
        (TAINT_PIG, QUAD_TEX, QUAD, false),
        (TAINT_SHEEP, QUAD_TEX, QUAD, false),
        (TAINT_SPIDER, QUAD_TEX, QUAD, false),
        (MIND_SPIDER, QUAD_TEX, QUAD, false),
        (TAINT_SWARM, BAT_TEX, BAT, false),
        (THAUMIC_SLIME, BALL_TEX, BALL, false),
    ];
    for (name, texture, parts, tinted) in kinds {
        event.renderers.register(
            format!("{PREFIX}{name}"),
            Arc::new(Body {
                sprite: format!("{PREFIX}entity/{name}"),
                texture,
                parts,
                tinted,
            }),
        );
    }
}
