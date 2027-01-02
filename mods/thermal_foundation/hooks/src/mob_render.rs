use mod_api::*;
use std::sync::Arc;

const MOBS: [&str; 3] = ["blizz", "blitz", "basalz"];
const BOLTS: [&str; 3] = ["blizz_bolt", "blitz_bolt", "basalz_bolt"];
const SPIN: f32 = 0.1;
const RINGS: [(f32, f32); 3] = [(9.0, -2.0), (7.0, 2.0), (5.0, 11.0)];

#[derive(Clone, Copy)]
enum Move {
    Still,
    Spin,
    Head,
}

struct Part {
    pivot: [f32; 3],
    origin: [f32; 3],
    size: [f32; 3],
    tex: [f32; 2],
    motion: Move,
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

fn head() -> Part {
    Part {
        pivot: [0.0, 16.0, 0.0],
        origin: [-4.0; 3],
        size: [8.0; 3],
        tex: [0.0, 0.0],
        motion: Move::Head,
    }
}

fn rods() -> Vec<Part> {
    let mut parts = Vec::with_capacity(12);
    for (ring, (radius, height)) in RINGS.into_iter().enumerate() {
        let phase = ring as f32 * std::f32::consts::FRAC_PI_4;
        for k in 0..4 {
            let angle = k as f32 * std::f32::consts::FRAC_PI_2 + phase;
            let (x, z) = (radius * angle.cos(), radius * angle.sin());
            parts.push(Part {
                pivot: [0.0, 16.0, 0.0],
                origin: [x - 1.0, height, z - 1.0],
                size: [2.0, 8.0, 2.0],
                tex: [0.0, 16.0],
                motion: Move::Spin,
            });
        }
    }
    parts
}

fn bolt() -> Part {
    Part {
        pivot: [0.0, 8.0, 0.0],
        origin: [-2.0; 3],
        size: [4.0; 3],
        tex: [0.0, 0.0],
        motion: Move::Still,
    }
}

struct Body {
    sprite: String,
    texture: [f32; 2],
    parts: Vec<Part>,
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
        for part in &self.parts {
            let mut angles = [0.0f32; 3];
            match (part.motion, &entity.living) {
                (Move::Spin, _) => angles[1] = entity.age * SPIN,
                (Move::Head, Some(living)) => {
                    angles[0] = living.x_rot.to_radians();
                    angles[1] = living.y_rot.to_radians();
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
                faces(&self.sprite, self.texture, part),
                0xFFFFFF,
            );
            draw.pop();
        }
        Ok(())
    }
}

pub fn register(event: &mut RegisterEntityRenderersEvent<'_>) {
    for name in MOBS {
        let mut parts = vec![head()];
        parts.extend(rods());
        event.renderers.register(
            format!("thermal_foundation:{name}"),
            Arc::new(Body {
                sprite: format!("thermal_foundation:entity/{name}"),
                texture: [64.0, 32.0],
                parts,
            }),
        );
    }
    for name in BOLTS {
        event.renderers.register(
            format!("thermal_foundation:{name}"),
            Arc::new(Body {
                sprite: format!("thermal_foundation:entity/{name}"),
                texture: [16.0, 16.0],
                parts: vec![bolt()],
            }),
        );
    }
}
