use super::{NAMES, PREFIX, SUFFIX};
use mod_api::*;
use std::sync::Arc;

const TEX: [f32; 2] = [64.0, 64.0];
const PI: f32 = std::f32::consts::PI;

#[derive(Clone, Copy)]
enum Move {
    Still,
    Head,
    Swing(f32, f32),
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

const GOLEM: &[Part] = &[
    part(
        [0.0, 24.0, 0.0],
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        [0.0, 0.0],
        Move::Head,
    ),
    part(
        [0.0, 24.0, 0.0],
        [-5.0, 0.0, -3.0],
        [10.0, 12.0, 6.0],
        [16.0, 16.0],
        Move::Still,
    ),
    part(
        [-7.0, 22.0, 0.0],
        [-3.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [40.0, 16.0],
        Move::Swing(0.0, 0.8),
    ),
    part(
        [7.0, 22.0, 0.0],
        [-1.0, -2.0, -2.0],
        [4.0, 12.0, 4.0],
        [40.0, 32.0],
        Move::Swing(PI, 0.8),
    ),
    part(
        [-2.0, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [0.0, 16.0],
        Move::Swing(PI, 0.6),
    ),
    part(
        [2.0, 12.0, 0.0],
        [-2.0, 0.0, -2.0],
        [4.0, 12.0, 4.0],
        [16.0, 48.0],
        Move::Swing(0.0, 0.6),
    ),
];

pub struct Body {
    sprite: String,
    parts: &'static [Part],
}

impl EntityRenderer for Body {
    fn submit(
        &self,
        entity: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        if let Some(living) = &entity.living {
            draw.rotate_about([0.0, 1.0, 0.0], -living.body_rot, [0.0; 3]);
        }
        self.draw_parts(entity, draw);
        Ok(())
    }
}

impl Body {
    fn draw_parts(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) {
        let tint = if entity.living.is_some_and(|living| living.has_red_overlay) {
            0xFFB3B3
        } else {
            0xFFFFFF
        };
        for part in self.parts {
            let mut angles = [0.0f32; 3];
            match (part.motion, &entity.living) {
                (Move::Head, Some(living)) => {
                    angles[0] = living.x_rot.to_radians();
                    angles[1] = living.y_rot.to_radians();
                }
                (Move::Swing(phase, reach), Some(living)) => {
                    angles[0] = (living.walk_animation_pos * 0.6662 + phase).cos()
                        * reach
                        * living.walk_animation_speed;
                }
                _ => {}
            }
            let [x, y, z] = part.pivot;
            let [ox, oy, oz] = part.origin;
            let [w, h, d] = part.size;
            draw.push();
            draw.translate([-x / 16.0, 1.5 - y / 16.0, z / 16.0]);
            draw.rotate_about([0.0, 1.0, 0.0], -angles[1].to_degrees(), [0.0; 3]);
            draw.rotate_about([1.0, 0.0, 0.0], -angles[0].to_degrees(), [0.0; 3]);
            let _ = draw.cube(
                [-(ox + w), -(oy + h), oz],
                [-ox, -oy, oz + d],
                faces(&self.sprite, part),
                tint,
            );
            draw.pop();
        }
    }
}

fn faces<'a>(sprite: &'a str, part: &Part) -> [Option<CubeFace<'a>>; 6] {
    let [x, y] = part.tex;
    let [w, h, d] = part.size;
    let uv = |u0: f32, v0: f32, u: f32, v: f32| {
        Some(CubeFace::new(sprite).with_uv([
            u0 * 16.0 / TEX[0],
            v0 * 16.0 / TEX[1],
            (u0 + u) * 16.0 / TEX[0],
            (v0 + v) * 16.0 / TEX[1],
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
    for name in NAMES {
        event.renderers.register(
            format!("{PREFIX}{name}{SUFFIX}"),
            Arc::new(Body {
                sprite: format!("{PREFIX}entity/{name}{SUFFIX}"),
                parts: GOLEM,
            }),
        );
    }
}
