//! The Thaumometer held up in both hands: the still dial, and over it the needle that turns to the nearest aura
//! node the client knows (`HandheldItemRenderer#renderThaumometer`). It takes the place of the item's own model,
//! whose needle stands still.

use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Instant;

use mod_api::{BlockEntityDrawContext, ClientHost, ItemKey, Registrar, RenderHandEvent};
use tc::client::needle::{Angles, View, aim, bob};

use super::held_items::in_both_hands;
use crate::glue::aura_sync::with_known;

const DIAL: &str = "thaumrust_3:item/thaumometer";
const NEEDLE: &str = "thaumrust_3:item/thaumometer_needle";
const ORIGIN: [f32; 3] = [0.0; 3];
/// A texel, which is also how thick the item is.
const TEXEL: f32 = 1.0 / 16.0;

static ITEM: OnceLock<ItemKey> = OnceLock::new();
/// The needle and when it last moved.
static MOVED: Mutex<Option<(Angles, Instant)>> = Mutex::new(None);

pub fn register(r: &mut dyn Registrar) {
    ITEM.get_or_init(|| r.item_key("thaumrust_3:thaumometer"));
}

/// True when it drew the Thaumometer: the item's own model is then to be left out.
pub fn render_hand(host: &dyn ClientHost, event: &mut RenderHandEvent<'_, '_>) -> bool {
    let Some(item) = ITEM.get() else {
        return false;
    };
    in_both_hands(host, event, *item, |draw, tilt| {
        let bob = bob(draw.animation_time());
        let needle = moved(goal(host, tilt, bob).unwrap_or_default());
        draw.scale([2.0; 3]);
        flat_item(draw, DIAL);
        draw.push();
        draw.translate([0.1, 0.1, 0.0]);
        draw.scale([0.8; 3]);
        draw.translate([0.5, 0.5 + bob, 0.0]);
        draw.rotate_about([0.0, 0.0, 1.0], needle.turn, ORIGIN);
        draw.rotate_about([1.0, 0.0, 0.0], needle.tip, ORIGIN);
        draw.translate([-0.5, -0.5, 0.0]);
        draw.set_glint(true);
        flat_item(draw, NEEDLE);
        draw.set_glint(false);
        draw.pop();
    })
}

/// The angles to the nearest node; None without one.
fn goal(host: &dyn ClientHost, tilt: f32, bob: f32) -> Option<Angles> {
    let eye = host.camera()?.position;
    let [yaw, pitch] = host.local_rotation()?;
    let node = with_known(host, |known, dimension| {
        known.closest(dimension, eye).map(|node| node.pos)
    })??;
    Some(aim(node, View { eye, yaw, pitch }, tilt, bob))
}

/// Moves the needle on for the time since it was last drawn.
fn moved(goal: Angles) -> Angles {
    let now = Instant::now();
    let mut kept = MOVED.lock().unwrap_or_else(PoisonError::into_inner);
    let (needle, last) = kept.get_or_insert((Angles::default(), now));
    needle.ease(goal, now.duration_since(*last).as_secs_f32());
    *last = now;
    *needle
}

/// A flat item from 0 to 1, a texel thick towards negative z (`renderItemIn2D`), its picture turned half round.
fn flat_item(draw: &mut dyn BlockEntityDrawContext, sprite: &str) {
    for (corners, uv) in faces() {
        draw.quad(sprite, corners, uv, 0xFF_FFFF);
    }
}

type Face = ([[f32; 3]; 4], [f32; 4]);

/// The two sides, then the edges of every column and row of texels; the empty ones do not show.
fn faces() -> impl Iterator<Item = Face> {
    let back = -TEXEL;
    let sides = [
        (
            [
                [1.0, 1.0, back],
                [1.0, 0.0, back],
                [0.0, 0.0, back],
                [0.0, 1.0, back],
            ],
            [0.0, 0.0, 16.0, 16.0],
        ),
        (
            [
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
            ],
            [16.0, 0.0, 0.0, 16.0],
        ),
    ];
    let edges = (0..16_u8).flat_map(move |i| {
        let low = f32::from(i) * TEXEL;
        let high = low + TEXEL;
        let texel = 15.5 - f32::from(i);
        let column = [texel, 0.0, texel, 16.0];
        let row = [0.0, texel, 16.0, texel];
        [
            (
                [
                    [low, 1.0, back],
                    [low, 0.0, back],
                    [low, 0.0, 0.0],
                    [low, 1.0, 0.0],
                ],
                column,
            ),
            (
                [
                    [high, 1.0, 0.0],
                    [high, 0.0, 0.0],
                    [high, 0.0, back],
                    [high, 1.0, back],
                ],
                column,
            ),
            (
                [
                    [1.0, low, back],
                    [1.0, low, 0.0],
                    [0.0, low, 0.0],
                    [0.0, low, back],
                ],
                row,
            ),
            (
                [
                    [1.0, high, 0.0],
                    [1.0, high, back],
                    [0.0, high, back],
                    [0.0, high, 0.0],
                ],
                row,
            ),
        ]
    });
    sides.into_iter().chain(edges)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The way a face looks: across its first two edges, as the engine takes it for the light.
    fn normal([a, b, c, _]: [[f32; 3]; 4]) -> [f32; 3] {
        let u: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
        let v: [f32; 3] = std::array::from_fn(|i| c[i] - a[i]);
        let cross = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        cross.map(|c| if c == 0.0 { 0.0 } else { c.signum() })
    }

    #[test]
    fn faces_look_outwards() {
        let normals: Vec<_> = faces().map(|(corners, _)| normal(corners)).collect();
        assert_eq!(normals.len(), 2 + 4 * 16);
        assert_eq!(normals[0], [0.0, 0.0, -1.0]);
        assert_eq!(normals[1], [0.0, 0.0, 1.0]);
        for edges in normals[2..].chunks(4) {
            assert_eq!(edges[0], [-1.0, 0.0, 0.0]);
            assert_eq!(edges[1], [1.0, 0.0, 0.0]);
            assert_eq!(edges[2], [0.0, -1.0, 0.0]);
            assert_eq!(edges[3], [0.0, 1.0, 0.0]);
        }
    }

    #[test]
    fn edges_have_the_texel_they_border() {
        // On the sides, u is 16 - 16x and v is 16 - 16y.
        for (i, edges) in faces().skip(2).collect::<Vec<_>>().chunks(4).enumerate() {
            let middle = (i as f32 + 0.5) * TEXEL;
            assert_eq!(edges[0].1[0], 16.0 - 16.0 * middle);
            assert_eq!(edges[2].1[1], 16.0 - 16.0 * middle);
        }
    }
}
