use super::PREFIX;
use mod_api::*;
use std::sync::Arc;

const TEX: [f32; 2] = [64.0, 64.0];
const PI: f32 = std::f32::consts::PI;
const FLAP: f32 = 0.6;
const FLAP_REACH: f32 = 0.8;
const SWAY: f32 = 0.15;

#[derive(Clone, Copy)]
pub(super) enum Move {
    Still,
    Head,
    Swing(f32, f32),
    Flap(f32),
    Sway(f32),
}

#[derive(Clone, Copy)]
pub(super) struct Part {
    pivot: [f32; 3],
    origin: [f32; 3],
    size: [f32; 3],
    tex: [f32; 2],
    motion: Move,
}

pub(super) const fn part(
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

fn with(mut base: Vec<Part>, extra: &[Part]) -> Vec<Part> {
    base.extend_from_slice(extra);
    base
}

fn head() -> Part {
    part(
        [0.0, 0.0, 0.0],
        [-4.0, -8.0, -4.0],
        [8.0, 8.0, 8.0],
        [0.0, 0.0],
        Move::Head,
    )
}

fn biped(extra: &[Part]) -> Vec<Part> {
    with(
        vec![
            head(),
            part(
                [0.0, 0.0, 0.0],
                [-4.0, 0.0, -2.0],
                [8.0, 12.0, 4.0],
                [16.0, 16.0],
                Move::Still,
            ),
            part(
                [-5.0, 2.0, 0.0],
                [-3.0, -2.0, -2.0],
                [4.0, 12.0, 4.0],
                [40.0, 16.0],
                Move::Swing(0.0, 2.0),
            ),
            part(
                [5.0, 2.0, 0.0],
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
        ],
        extra,
    )
}

fn quadruped(body: [f32; 3], extra: &[Part]) -> Vec<Part> {
    let [w, h, d] = body;
    with(
        vec![
            head(),
            part(
                [0.0, 12.0, 0.0],
                [-w / 2.0, -h, -d / 2.0],
                [w, h, d],
                [16.0, 16.0],
                Move::Still,
            ),
            part(
                [-2.0, 12.0, -3.0],
                [-2.0, 0.0, -2.0],
                [4.0, 12.0, 4.0],
                [40.0, 16.0],
                Move::Swing(0.0, 1.4),
            ),
            part(
                [2.0, 12.0, -3.0],
                [-2.0, 0.0, -2.0],
                [4.0, 12.0, 4.0],
                [32.0, 48.0],
                Move::Swing(PI, 1.4),
            ),
            part(
                [-2.0, 12.0, 3.0],
                [-2.0, 0.0, -2.0],
                [4.0, 12.0, 4.0],
                [0.0, 16.0],
                Move::Swing(PI, 1.4),
            ),
            part(
                [2.0, 12.0, 3.0],
                [-2.0, 0.0, -2.0],
                [4.0, 12.0, 4.0],
                [16.0, 48.0],
                Move::Swing(0.0, 1.4),
            ),
        ],
        extra,
    )
}

fn bird(body: [f32; 3], extra: &[Part]) -> Vec<Part> {
    let [w, h, d] = body;
    with(
        vec![
            head(),
            part(
                [0.0, 12.0, 0.0],
                [-w / 2.0, -h, -d / 2.0],
                [w, h, d],
                [16.0, 16.0],
                Move::Still,
            ),
            part(
                [-w / 2.0, 12.0 - h / 2.0, 0.0],
                [-1.0, -2.0, -2.0],
                [1.0, 4.0, 4.0],
                [48.0, 40.0],
                Move::Flap(-1.0),
            ),
            part(
                [w / 2.0, 12.0 - h / 2.0, 0.0],
                [0.0, -2.0, -2.0],
                [1.0, 4.0, 4.0],
                [48.0, 40.0],
                Move::Flap(1.0),
            ),
            part(
                [-1.5, 12.0, 0.0],
                [-0.5, 0.0, -0.5],
                [1.0, 12.0, 1.0],
                [0.0, 48.0],
                Move::Swing(0.0, 0.6),
            ),
            part(
                [1.5, 12.0, 0.0],
                [-0.5, 0.0, -0.5],
                [1.0, 12.0, 1.0],
                [8.0, 48.0],
                Move::Swing(PI, 0.6),
            ),
        ],
        extra,
    )
}

fn spider(extra: &[Part]) -> Vec<Part> {
    with(
        vec![
            part(
                [0.0, 16.0, -6.0],
                [-4.0, -4.0, -4.0],
                [8.0, 8.0, 8.0],
                [0.0, 0.0],
                Move::Head,
            ),
            part(
                [0.0, 16.0, 0.0],
                [-4.0, -3.0, -2.0],
                [8.0, 6.0, 4.0],
                [16.0, 16.0],
                Move::Still,
            ),
            part(
                [-3.0, 16.0, -2.0],
                [-2.0, 0.0, -2.0],
                [4.0, 8.0, 4.0],
                [40.0, 16.0],
                Move::Swing(0.0, 1.0),
            ),
            part(
                [3.0, 16.0, -2.0],
                [-2.0, 0.0, -2.0],
                [4.0, 8.0, 4.0],
                [32.0, 48.0],
                Move::Swing(PI, 1.0),
            ),
            part(
                [-3.0, 16.0, 2.0],
                [-2.0, 0.0, -2.0],
                [4.0, 8.0, 4.0],
                [0.0, 16.0],
                Move::Swing(PI, 1.0),
            ),
            part(
                [3.0, 16.0, 2.0],
                [-2.0, 0.0, -2.0],
                [4.0, 8.0, 4.0],
                [16.0, 48.0],
                Move::Swing(0.0, 1.0),
            ),
        ],
        extra,
    )
}

fn spider8(extra: &[Part]) -> Vec<Part> {
    let mut legs = Vec::new();
    for z in [-4.0_f32, 0.0] {
        legs.push(part(
            [-3.0, 16.0, z],
            [-2.0, 0.0, -2.0],
            [4.0, 8.0, 4.0],
            [40.0, 16.0],
            Move::Swing(PI, 1.0),
        ));
        legs.push(part(
            [3.0, 16.0, z],
            [-2.0, 0.0, -2.0],
            [4.0, 8.0, 4.0],
            [32.0, 48.0],
            Move::Swing(0.0, 1.0),
        ));
    }
    legs.extend_from_slice(extra);
    spider(&legs)
}

fn antler(x: f32) -> Part {
    part(
        [x, 16.0, 0.0],
        [-1.0, -6.0, -1.0],
        [2.0, 6.0, 2.0],
        [0.0, 40.0],
        Move::Head,
    )
}

fn horn(x: f32) -> Part {
    part(
        [x, 16.0, 0.0],
        [-1.0, -4.0, -1.0],
        [2.0, 3.0, 2.0],
        [24.0, 40.0],
        Move::Head,
    )
}

fn tusk(x: f32) -> Part {
    part(
        [x, 20.0, -4.0],
        [-0.5, -2.0, -1.0],
        [1.0, 3.0, 1.0],
        [16.0, 40.0],
        Move::Head,
    )
}

fn beak(z: f32) -> Part {
    part(
        [0.0, 20.0, z],
        [-1.0, -2.0, -1.0],
        [2.0, 2.0, 2.0],
        [40.0, 40.0],
        Move::Head,
    )
}

fn ear(x: f32) -> Part {
    part(
        [x, 24.0, 0.0],
        [-0.5, -10.0, -0.5],
        [1.0, 5.0, 1.0],
        [40.0, 40.0],
        Move::Head,
    )
}

fn tail() -> Part {
    part(
        [0.0, 18.0, 3.0],
        [-1.0, -3.0, 0.0],
        [2.0, 6.0, 2.0],
        [32.0, 40.0],
        Move::Sway(SWAY),
    )
}

fn proboscis() -> Part {
    part(
        [0.0, 20.0, -4.0],
        [-0.5, -0.5, -3.0],
        [1.0, 1.0, 3.0],
        [40.0, 40.0],
        Move::Head,
    )
}

fn staff() -> Part {
    part(
        [6.0, 24.0, 0.0],
        [0.0, -12.0, -0.5],
        [1.0, 12.0, 1.0],
        [48.0, 40.0],
        Move::Still,
    )
}

pub struct Body {
    sprite: String,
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
        let tint = if entity.living.is_some_and(|living| living.has_red_overlay) {
            0xFFB3B3
        } else {
            0xFFFFFF
        };
        for part in &self.parts {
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
                (Move::Flap(sign), _) => {
                    angles[2] = sign * (entity.age * FLAP).sin() * FLAP_REACH;
                }
                (Move::Sway(reach), _) => {
                    angles[1] = (entity.age * 0.2).sin() * reach;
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
    let kinds: Vec<(&str, Vec<Part>)> = vec![
        (
            "deer",
            quadruped([8.0, 8.0, 4.0], &[antler(-3.0), antler(3.0), tail()]),
        ),
        (
            "bighorn",
            quadruped([8.0, 8.0, 4.0], &[horn(-3.0), horn(3.0)]),
        ),
        ("boar", quadruped([8.0, 6.0, 4.0], &[tusk(-2.0), tusk(2.0)])),
        ("bunny", quadruped([6.0, 6.0, 4.0], &[ear(-1.5), ear(1.5)])),
        ("squirrel", quadruped([4.0, 4.0, 4.0], &[tail()])),
        ("penguin", bird([6.0, 8.0, 4.0], &[beak(-3.0)])),
        ("raven", bird([4.0, 6.0, 4.0], &[beak(-3.0)])),
        ("tiny_bird", bird([2.0, 3.0, 2.0], &[beak(-2.0)])),
        ("mosquito_swarm", bird([3.0, 4.0, 3.0], &[proboscis()])),
        ("mobile_firefly", bird([2.0, 2.0, 2.0], &[])),
        ("death_tome", bird([4.0, 4.0, 1.0], &[])),
        ("redcap", biped(&[])),
        ("redcap_sapper", biped(&[])),
        ("kobold", biped(&[])),
        ("skeleton_druid", biped(&[staff()])),
        ("wraith", biped(&[])),
        ("king_spider", spider(&[])),
        ("hedge_spider", spider8(&[])),
        ("swarm_spider", spider8(&[])),
        ("hostile_wolf", quadruped([6.0, 5.0, 8.0], &[tail()])),
        ("mist_wolf", quadruped([10.0, 8.0, 12.0], &[tail()])),
        ("minotaur", biped(&[horn(-3.0), horn(3.0)])),
        ("naga", quadruped([8.0, 8.0, 12.0], &[])),
        ("naga_segment", quadruped([8.0, 8.0, 8.0], &[])),
        ("maze_slime", quadruped([6.0, 6.0, 6.0], &[])),
        ("slime_beetle", spider8(&[])),
        ("fire_beetle", spider8(&[])),
        ("pinch_beetle", spider8(&[])),
        ("tower_golem", biped(&[])),
        ("towerwood_borer", spider8(&[])),
        ("tower_broodling", spider8(&[])),
        ("boggard", biped(&[])),
        ("loyal_zombie", biped(&[])),
    ];
    for (name, parts) in kinds.into_iter().chain(super::boss_models::kinds()) {
        event.renderers.register(
            format!("{PREFIX}{name}"),
            Arc::new(Body {
                sprite: format!("{PREFIX}entity/{name}"),
                parts,
            }),
        );
    }
}
