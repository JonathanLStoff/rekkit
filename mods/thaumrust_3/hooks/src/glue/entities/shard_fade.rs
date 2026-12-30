//! The fading of a frost shard at rest (`RenderFrostShard`): the same crystal, ever clearer.
//!
//! A box of the engine takes no alpha, and its translucent quads draw only a texture made in code. So this makes
//! one: the shard's own texture many times over, each copy clearer than the last.

use mod_api::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The shard's texture once more among the block sprites: only those can be read back as pixels.
const SPRITE: &str = "thaumrust_3:block/frost_shard_fade";
const SPRITE_PNG: &[u8] = include_bytes!("frostshard.png");
const SHEET: &str = "thaumrust_3:dynamic/frost_shard_fade";
/// The copies lie in a square of this many a side.
const ACROSS: usize = 6;
const STEPS: usize = ACROSS * ACROSS;
/// The most pixels a side a copy keeps of a detailed texture.
const MOST: usize = 128;

#[derive(Clone, Copy)]
enum Made {
    /// Not tried in this world.
    No,
    /// It could not be made: not tried again until the next world.
    Refused,
    Yes(RenderTypeRef),
}

static MADE: Mutex<Made> = Mutex::new(Made::No);

fn made() -> MutexGuard<'static, Made> {
    MADE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// No world is open: the next one makes the sheet anew.
pub fn forget() {
    *made() = Made::No;
}

/// `register_runtime_sprites`.
pub fn sprites(event: &mut RegisterRuntimeSpritesEvent<'_>) {
    match Identifier::parse(SPRITE) {
        Ok(id) => event.sprites.push(RuntimeSprite {
            atlas: TextureAtlas::Blocks,
            id,
            png: SPRITE_PNG.to_vec(),
        }),
        Err(error) => log::error!("{SPRITE} is no name for a sprite: {error:?}"),
    }
}

/// Makes the sheet if this world has none yet. Called once a shard lies in view:
/// reading the pixels is slow.
pub fn prepare(host: &mut dyn ClientHost) {
    if !matches!(*made(), Made::No) {
        return;
    }
    let sheet = make(host);
    if let Err(error) = &sheet {
        log::warn!("resting frost shards do not fade: {error}");
    }
    *made() = sheet.map_or(Made::Refused, Made::Yes);
}

fn make(host: &mut dyn ClientHost) -> Result<RenderTypeRef, String> {
    let id = Identifier::parse(SHEET).map_err(|error| format!("{error:?}"))?;
    let sprite = host.texture_sprites(&[SPRITE]).into_iter().flatten().next();
    let sprite = sprite.ok_or("no such sprite")?;
    let pixels = host.sprite_pixels(&[sprite])?.into_iter().flatten().next();
    let (side, sheet) = sheet(&pixels.ok_or("the sprite has no pixels")?);
    match host.create_dynamic_texture(&id, side as u32, side as u32, &sheet) {
        // The name is taken when it is still there from the world before.
        Ok(()) | Err(DynamicTextureError::NameTaken) => {
            Ok(host.render_assets().entity_translucent(&id))
        }
        Err(error) => Err(format!("{error:?}")),
    }
}

/// All the copies of a square RGBA picture (the engine stretches a sprite to a square), and the pixels a side of the whole.
fn sheet(picture: &[u8]) -> (usize, Vec<u8>) {
    let edge = (picture.len() / 4).isqrt();
    let size = edge.min(MOST);
    let side = size * ACROSS;
    let mut sheet = Vec::with_capacity(side * side * 4);
    for y in 0..side {
        for x in 0..side {
            let step = y / size * ACROSS + x / size;
            let from = |c: usize| c % size * edge / size;
            let at = (from(y) * edge + from(x)) * 4;
            sheet.extend_from_slice(&picture[at..at + 3]);
            sheet.push((f32::from(picture[at + 3]) * alpha(step)).round() as u8);
        }
    }
    (side, sheet)
}

/// How much is left of a copy: the middle of the alphas it stands for.
fn alpha(step: usize) -> f32 {
    (step as f32 + 0.5) / STEPS as f32
}

/// The copy for an alpha. None for a shard that is still whole.
fn step(alpha: f32) -> Option<usize> {
    (alpha < 1.0).then(|| ((alpha.max(0.0) * STEPS as f32) as usize).min(STEPS - 1))
}

/// The clearer copy of the texture that a shard is drawn with.
#[derive(Clone, Copy)]
pub struct Faded {
    sheet: RenderTypeRef,
    step: usize,
}

/// None when the shard is drawn whole: it does not fade yet, or there is no sheet.
pub fn faded(alpha: f32) -> Option<Faded> {
    let step = step(alpha)?;
    match *made() {
        Made::Yes(sheet) => Some(Faded { sheet, step }),
        Made::No | Made::Refused => None,
    }
}

impl Faded {
    /// `BlockEntityDrawContext::cube` with this copy. `from` and `to` are in blocks.
    pub fn cube(
        self,
        draw: &mut dyn BlockEntityDrawContext,
        from: [f32; 3],
        to: [f32; 3],
        faces: &[[f32; 4]; 6],
    ) {
        for (corners, uv) in corners(from, to).into_iter().zip(faces) {
            draw.textured_quad(self.sheet, corners, on_sheet(self.step, *uv), 0xFF_FFFF);
        }
    }
}

/// The corners of a box's faces: down, up, north, south, west, east, each from its top left against the clock.
fn corners([x, y, z]: [f32; 3], [x2, y2, z2]: [f32; 3]) -> [[[f32; 3]; 4]; 6] {
    [
        [[x, y, z2], [x, y, z], [x2, y, z], [x2, y, z2]],
        [[x, y2, z], [x, y2, z2], [x2, y2, z2], [x2, y2, z]],
        [[x2, y2, z], [x2, y, z], [x, y, z], [x, y2, z]],
        [[x, y2, z2], [x, y, z2], [x2, y, z2], [x2, y2, z2]],
        [[x, y2, z], [x, y, z], [x, y, z2], [x, y2, z2]],
        [[x2, y2, z2], [x2, y, z2], [x2, y, z], [x2, y2, z]],
    ]
}

/// Where a face's texels (16 a side) lie on the sheet, by corner.
fn on_sheet(step: usize, [u, v, u2, v2]: [f32; 4]) -> [[f32; 2]; 4] {
    let copy = [step % ACROSS, step / ACROSS].map(|c| c as f32);
    [[u, v], [u, v2], [u2, v2], [u2, v]]
        .map(|at| std::array::from_fn(|i| (copy[i] + at[i] / 16.0) / ACROSS as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_picture_is_the_content_file() {
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../content/assets/thaumrust_3/textures/entity/frostshard.png"
        );
        assert!(
            std::fs::read(file).unwrap() == SPRITE_PNG,
            "copy {file} here again"
        );
    }

    #[test]
    fn a_whole_shard_has_no_copy_and_a_gone_one_the_clearest() {
        assert_eq!(step(1.0), None);
        assert_eq!(step(0.999), Some(STEPS - 1));
        assert_eq!(step(0.0), Some(0));
        assert_eq!(step(-1.0), Some(0));
        for part in 0..100 {
            let wanted = part as f32 / 100.0;
            let drawn = alpha(step(wanted).unwrap());
            assert!((drawn - wanted).abs() <= 0.51 / STEPS as f32);
        }
    }

    #[test]
    fn the_sheet_holds_the_picture_clearer_and_clearer() {
        let picture: Vec<u8> = (0..4).flat_map(|n| [n, n + 10, n + 20, 255]).collect();
        let (side, sheet) = sheet(&picture);
        assert_eq!(side, 2 * ACROSS);
        assert_eq!(sheet.len(), side * side * 4);
        let pixel = |x: usize, y: usize| &sheet[(y * side + x) * 4..][..4];
        // The last pixel of the first copy and of the last.
        assert_eq!(pixel(1, 1), [3, 13, 23, 4]);
        assert_eq!(pixel(side - 1, side - 1), [3, 13, 23, 251]);
    }

    #[test]
    fn a_detailed_picture_is_made_smaller() {
        let edge = 2 * MOST;
        let (side, sheet) = sheet(&vec![255; edge * edge * 4]);
        assert_eq!(side, MOST * ACROSS);
        assert_eq!(sheet.len(), side * side * 4);
    }

    #[test]
    fn a_face_lies_in_its_own_copy() {
        let last = on_sheet(STEPS - 1, [0.0, 0.0, 16.0, 16.0]);
        let low = (ACROSS - 1) as f32 / ACROSS as f32;
        for (at, wanted) in last
            .iter()
            .flatten()
            .zip([low, low, low, 1.0, 1.0, 1.0, 1.0, low])
        {
            assert!((at - wanted).abs() < 1.0e-6);
        }
    }

    #[test]
    fn every_face_looks_out_of_the_box() {
        let out = [
            [0.0, -1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, -1.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
        ];
        for ([a, b, c, _], out) in corners([0.0; 3], [1.0; 3]).into_iter().zip(out) {
            let p: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
            let q: [f32; 3] = std::array::from_fn(|i| c[i] - b[i]);
            let cross = std::array::from_fn(|i| {
                let (j, k) = ((i + 1) % 3, (i + 2) % 3);
                p[j] * q[k] - p[k] * q[j]
            });
            assert_eq!(cross, out);
        }
    }
}
