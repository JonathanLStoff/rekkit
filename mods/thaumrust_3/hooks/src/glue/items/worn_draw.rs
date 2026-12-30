//! The aspects of the block looked at, as icons in the world: with the Goggles of Revealing those in a warded jar,
//! alembic or crucible, and those the Pickaxe of the Core has found (`RenderEventHandler#blockHighlight`).

use crate::glue::client::glow::argb;
use crate::glue::client::goggles_hud::worn;
use mod_api::*;
use rekkit_hooks::machine;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Instant;
use tc::alembic::{self, Alembic};
use tc::aspects::aspect::Aspect;
use tc::aspects::list::AspectList;
use tc::crucible::{self, Crucible};
use tc::warded_jar::{self, Jar};

const ICONS: &str = "thaumrust_3:aspect_tags";
const DIGITS: &str = "thaumrust_3:aspect_digits";
/// The original's sheet, 8 icons to a row by the aspect's id.
const SHEET: &str = "thaumrust_3:block/aspect_tags";

/// The size the icons would grow to, in blocks, if they did not shrink as well.
const FULL: f32 = 0.31;
/// What each frame of the original takes from the size, with icons shown or without.
const SHRINKS: f32 = 0.005;
/// The original goes a step a frame; here at this many a second, whatever the frame rate.
const FRAMES: f32 = 60.0;
/// The most steps at once, after a time with nothing drawn.
const MOST_STEPS: f32 = 3.0;

const IN_A_ROW: usize = 5;
const OPACITY: f32 = 0.75;
/// A pixel of the amount, for an icon of 1.
const PIXEL: f64 = 0.04;
const EDGE: u32 = 0xFF11_1111;
const WHITE: u32 = 0xFFFF_FFFF;

/// Aspects shown at a block, on the side `face`.
#[derive(Debug, Clone, PartialEq)]
struct Tag {
    /// The corner of the block, moved to where the icons start from.
    at: [f64; 3],
    face: [i32; 3],
    aspects: AspectList,
}

struct Shown {
    /// Shrinks while nothing is shown; the pickaxe starts it anew.
    size: f32,
    drawn: Option<Instant>,
    /// What the pickaxe found last, and the block it was used on.
    found: Option<([i32; 3], Tag)>,
}

static SHOWN: Mutex<Shown> = Mutex::new(Shown {
    size: 0.0,
    drawn: None,
    found: None,
});

static PIPELINES: Mutex<Option<[RenderPipelineRef; 2]>> = Mutex::new(None);

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shown {
    fn find(&mut self, pos: [i32; 3], face: [i32; 3], aspects: AspectList) {
        self.size = 0.0;
        let at = [0, 1, 2].map(|i| f64::from(pos[i]) + f64::from(face[i]) / 2.0);
        self.found = Some((pos, Tag { at, face, aspects }));
    }
}

/// For the Pickaxe of the Core, on the client: shows `aspects` on that side of the block while it is looked at,
/// growing in anew.
pub fn found(pos: [i32; 3], face: [i32; 3], aspects: AspectList) {
    locked(&SHOWN).find(pos, face, aspects);
}

/// The size after `steps` frames of the original with so many tags shown. Each frame takes `SHRINKS`, then each tag
/// adds 0.031 less a tenth of the size. It comes to rest below 0.3, where the original stops the growth, so that
/// limit is never met.
fn resized(size: f32, tags: i32, steps: f32) -> f32 {
    if tags == 0 {
        return (size - SHRINKS * steps).max(0.0);
    }
    let kept = 0.9_f32.powi(tags);
    let rest = FULL - SHRINKS * kept / (1.0 - kept);
    rest - (rest - size) * kept.powf(steps)
}

/// What the goggles show at a block, from what the client knows of it.
fn revealed(block: &str, pos: [i32; 3], face: [i32; 3], nbt: &Compound) -> Option<Tag> {
    let (aspects, face, lift) = match block {
        warded_jar::BLOCK => {
            let jar: Jar = machine::load(nbt)?;
            (jar.aspects(), face, 0.0)
        }
        alembic::BLOCK => {
            let alembic: Alembic = machine::load(nbt)?;
            (alembic.aspects(), [0, 1, 0], 0.4)
        }
        crucible::BLOCK => {
            let crucible: Crucible = machine::load(nbt)?;
            (crucible.aspects().clone(), [0, 1, 0], 0.4)
        }
        _ => return None,
    };
    let [x, y, z] = pos.map(f64::from);
    let at = [x, y + lift, z];
    (!aspects.is_empty()).then_some(Tag { at, face, aspects })
}

/// Where each icon goes: steps to the viewer's left and rows up, in the icons' own spacing.
fn places(count: usize) -> impl Iterator<Item = (f32, f32)> {
    (0..count).map(move |index| {
        let (row, column) = (index / IN_A_ROW, index % IN_A_ROW);
        let in_row = (count - row * IN_A_ROW).min(IN_A_ROW);
        (column as f32 - in_row as f32 / 2.0 + 0.5, row as f32)
    })
}

/// An upright square that faces the viewer: `right` and `front` are level.
struct Board {
    centre: [f64; 3],
    right: [f64; 3],
    front: [f64; 3],
    size: f64,
}

impl Board {
    /// The point so far right, up and to the front of the centre, in sizes.
    fn point(&self, [right, up, front]: [f64; 3]) -> [f64; 3] {
        let lift = [0.0, up, 0.0];
        [0, 1, 2].map(|i| {
            let away = self.right[i] * right + lift[i] + self.front[i] * front;
            self.centre[i] + away * self.size
        })
    }

    /// `x` from left to right, `y` from top to bottom, `uv` of the top left and the bottom right.
    fn quad(&self, x: [f64; 2], y: [f64; 2], front: f64, uv: [f32; 4], color: u32) -> PipelineQuad {
        let [left, right] = x;
        let [top, bottom] = y;
        let corners = [[left, top], [left, bottom], [right, bottom], [right, top]];
        let corners = corners.map(|[x, y]| self.point([x, y, front]));
        let mut quad = PipelineQuad::spanning(corners, color);
        let [u0, v0, u1, v1] = uv;
        quad.uv = [[u0, v0], [u0, v1], [u1, v1], [u1, v0]];
        quad
    }

    fn icon(&self, aspect: Aspect) -> PipelineQuad {
        let [u, v] = [aspect.id() % 8, aspect.id() / 8].map(|cell| f32::from(cell) / 8.0);
        let parts = aspect.color().to_be_bytes();
        let [_, r, g, b] = parts.map(|part| f32::from(part) / 255.0);
        let color = argb(OPACITY, [r, g, b]);
        let uv = [u, v, u + 0.125, v + 0.125];
        self.quad([-0.5, 0.5], [0.5, -0.5], 0.0, uv, color)
    }

    /// The amount at the bottom right, first its shadow one pixel to the right and down.
    fn amount(&self, amount: i32, quads: &mut Vec<PipelineQuad>) {
        let text = amount.to_string();
        let start = 13.0 - text.len() as f64 * 6.0;
        for (shift, front, color) in [(1.0, 0.1, EDGE), (0.0, 0.2, WHITE)] {
            for (index, digit) in text.chars().enumerate() {
                let glyph = digit.to_digit(10).unwrap_or(10) as f32 * 8.0;
                let left = start + shift + index as f64 * 6.0;
                let top = 6.0 + shift;
                let x = [left, left + 5.0].map(|x| x * PIXEL);
                let y = [top, top + 7.0].map(|y| -y * PIXEL);
                let uv = [glyph, 0.0, glyph + 5.0, 7.0];
                quads.push(self.quad(x, y, front * PIXEL, uv, color));
            }
        }
    }
}

/// The icons and, over them, the digits of a tag seen from `camera`.
fn quads(tag: &Tag, size: f32, camera: [f64; 3]) -> [Vec<PipelineQuad>; 2] {
    let size = f64::from(size);
    let middle = [0, 1, 2].map(|i| tag.at[i] + 0.5 + size * 2.0 * f64::from(tag.face[i]));
    // Turned by the middle of the block, not of the icon.
    let [x, z] = [0, 2].map(|i| camera[i] - (tag.at[i] + 0.5));
    let (sin, cos) = x.atan2(z).sin_cos();
    let [right, front] = [[cos, 0.0, -sin], [sin, 0.0, cos]];
    let mut icons = Vec::new();
    let mut digits = Vec::new();
    for ((aspect, amount), (left, row)) in tag.aspects.iter().zip(places(tag.aspects.len())) {
        let left = f64::from(left) * size * size * 4.0;
        let up = f64::from(row) * size * 1.05;
        let [x, y, z] = middle;
        let board = Board {
            centre: [x - right[0] * left, y + up, z - right[2] * left],
            right,
            front,
            size,
        };
        icons.push(board.icon(aspect));
        board.amount(amount, &mut digits);
    }
    [icons, digits]
}

/// `register_render_pipelines`.
pub fn pipelines(event: &mut RegisterRenderPipelinesEvent<'_>) {
    let parsed = [
        ICONS,
        "thaumrust_3:runes",
        SHEET,
        DIGITS,
        "thaumrust_3:digits",
    ];
    let [Ok(icons), Ok(tinted), Ok(sheet), Ok(digits), Ok(glyphs)] = parsed.map(Identifier::parse)
    else {
        return;
    };
    let over = PipelineBlend::Translucent;
    let icons = RenderPipeline::new(icons, tinted, over, WorldDepth::Tested);
    let icons = icons.textured(PipelineTexture::Sprite(sheet));
    let digits = RenderPipeline::new(digits, glyphs, over, WorldDepth::Tested);
    event.pipelines.push(icons.optional());
    event.pipelines.push(digits.optional());
}

/// `client_setup` and `client_resources_reloaded`: a reload makes the pipelines anew.
pub fn resources_loaded(host: &dyn ClientHost) {
    let get = |id| {
        let id = Identifier::parse(id).ok()?;
        host.render_assets().render_pipeline(&id).ok()
    };
    let both = get(ICONS).zip(get(DIGITS));
    if both.is_none() {
        log::error!("no pipelines for the aspects of the block looked at: they are not drawn");
    }
    *locked(&PIPELINES) = both.map(|(icons, digits)| [icons, digits]);
}

/// `submit_custom_geometry`.
pub fn draw(host: &dyn ClientHost, event: &mut SubmitCustomGeometryEvent<'_>) {
    let Some(pipelines) = *locked(&PIPELINES) else {
        return;
    };
    let target = match host.crosshair_target() {
        Some(CrosshairTarget::Block { pos, hit, .. }) => Some(([pos.x, pos.y, pos.z], hit.face)),
        _ => None,
    };
    let in_view = target
        .filter(|_| worn(host))
        .and_then(|(pos, face)| looked_at(host, pos, face));
    let mut shown = locked(&SHOWN);
    let found = shown.found.as_ref();
    let found = found
        .filter(|(at, _)| target.is_some_and(|(pos, _)| pos == *at))
        .map(|(_, tag)| tag.clone());
    let now = Instant::now();
    let since = shown.drawn.replace(now).map_or(0.0, |last| {
        now.saturating_duration_since(last).as_secs_f32()
    });
    let steps = (since * FRAMES).min(MOST_STEPS);
    let tags = i32::from(found.is_some()) + i32::from(in_view.is_some());
    shown.size = resized(shown.size, tags, steps);
    for tag in [found, in_view].into_iter().flatten() {
        let layers = quads(&tag, shown.size, event.view.camera);
        for (pipeline, quads) in pipelines.into_iter().zip(&layers) {
            // Refused only when other mods have used up the view's quads: it misses a frame.
            if let Err(error) = event.draw.pipeline_quads(pipeline, quads) {
                log::debug!("aspects of a block are not drawn: {error:?}");
            }
        }
    }
}

fn looked_at(host: &dyn ClientHost, pos: [i32; 3], face: [i32; 3]) -> Option<Tag> {
    let level = host.level(host.dimension())?;
    let block = level.block(host, pos)?.id(host);
    if !block.starts_with("thaumrust_3:") {
        return None;
    }
    let nbt = host.block_entity(level, pos)?.data(host)?;
    revealed(&block, pos, face, &nbt)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(aspects: &[(Aspect, i32)]) -> AspectList {
        let mut list = AspectList::new();
        for &(aspect, amount) in aspects {
            list.add(aspect, amount);
        }
        list
    }

    #[track_caller]
    fn near(a: [f64; 3], b: [f64; 3]) {
        let same = a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
        assert!(same, "{a:?} is not {b:?}");
    }

    fn centre(quad: &PipelineQuad) -> [f64; 3] {
        [0, 1, 2].map(|i| quad.corners.iter().map(|corner| corner[i]).sum::<f64>() / 4.0)
    }

    fn jar_tag(aspects: &[(Aspect, i32)]) -> Tag {
        Tag {
            at: [0.0; 3],
            face: [0, 0, 1],
            aspects: list(aspects),
        }
    }

    /// A frame of the original: `renderLast` shrinks, then `blockHighlight` grows for each tag below its limit.
    fn original(mut size: f32, limits: &[f32]) -> f32 {
        if size > 0.0 {
            size -= 0.005;
        }
        for &limit in limits {
            if size < limit {
                size += 0.031 - size / 10.0;
            }
        }
        size
    }

    #[test]
    fn it_grows_by_the_originals_steps_and_rests_below_the_limit() {
        // The goggles, the pickaxe, and both on one block.
        for (limits, rest) in [
            (&[0.3][..], 0.265),
            (&[0.5][..], 0.265),
            (&[0.5, 0.3][..], 0.2887),
        ] {
            let tags = limits.len() as i32;
            let (mut theirs, mut size) = (0.005, 0.005);
            for _ in 0..200 {
                theirs = original(theirs, limits);
                size = resized(size, tags, 1.0);
                assert!((size - theirs).abs() < 1e-4, "{size} {theirs}");
            }
            assert!((size - rest).abs() < 1e-3, "{size} {rest}");
        }
    }

    #[test]
    fn it_shrinks_while_nothing_is_shown_and_grows_in_anew() {
        let (mut theirs, mut size) = (0.265, 0.265);
        for _ in 0..30 {
            theirs = original(theirs, &[]);
            size = resized(size, 0, 1.0);
            assert!((size - theirs).abs() < 1e-4, "{size} {theirs}");
        }
        assert!((size - 0.115).abs() < 1e-4);
        assert_eq!(resized(size, 0, 60.0), 0.0);
        let anew = resized(0.0, 1, 1.0);
        assert!(anew > 0.0 && anew < 0.05, "{anew}");
    }

    #[test]
    fn it_goes_by_time_and_not_by_our_frames() {
        for tags in 0..3 {
            let mut size = 0.1;
            for _ in 0..4 {
                size = resized(size, tags, 0.5);
            }
            assert!((resized(0.1, tags, 2.0) - size).abs() < 1e-6);
        }
    }

    #[test]
    fn rows_are_of_five_and_each_is_centred() {
        let all: Vec<_> = places(7).collect();
        let first = [-2.0, -1.0, 0.0, 1.0, 2.0].map(|left| (left, 0.0));
        assert_eq!(all[..5], first);
        assert_eq!(all[5..], [(-0.5, 1.0), (0.5, 1.0)]);
        assert_eq!(places(10).last(), Some((2.0, 1.0)));
        assert_eq!(places(1).next(), Some((0.0, 0.0)));
    }

    #[test]
    fn the_icon_faces_the_viewer_in_front_of_the_side_looked_at() {
        let tag = jar_tag(&[(Aspect::Fire, 37)]);
        let [icons, _] = quads(&tag, 0.3, [0.5, 1.6, 4.5]);
        assert_eq!(icons.len(), 1);
        // 0.6 from the middle; top left first, seen from the south.
        near(icons[0].corners[0], [0.35, 0.65, 1.1]);
        near(icons[0].corners[2], [0.65, 0.35, 1.1]);
        let id = Aspect::Fire.id();
        let cell = [id % 8, id / 8].map(|cell| f32::from(cell) / 8.0);
        assert_eq!(icons[0].uv[0], cell);
        assert_eq!(icons[0].uv[2], cell.map(|from| from + 0.125));
        assert_eq!(icons[0].color, 191 << 24 | Aspect::Fire.color());
        // Seen from the west, its right is the south.
        let [icons, _] = quads(&tag, 0.3, [-4.0, 1.6, 0.5]);
        near(icons[0].corners[3], [0.5, 0.65, 1.25]);
    }

    #[test]
    fn several_aspects_stand_side_by_side_from_the_right() {
        let tag = jar_tag(&[(Aspect::Fire, 1), (Aspect::Rock, 1)]);
        let [icons, _] = quads(&tag, 0.3, [0.5, 1.6, 4.5]);
        let (first, second) = if Aspect::Fire < Aspect::Rock {
            (Aspect::Fire, Aspect::Rock)
        } else {
            (Aspect::Rock, Aspect::Fire)
        };
        near(centre(&icons[0]), [0.68, 0.5, 1.1]);
        near(centre(&icons[1]), [0.32, 0.5, 1.1]);
        let colours = [first, second].map(|aspect| 191 << 24 | aspect.color());
        assert_eq!([icons[0].color, icons[1].color], colours);
    }

    #[test]
    fn the_amount_ends_at_the_bottom_right_white_over_its_shadow() {
        let tag = jar_tag(&[(Aspect::Fire, 37)]);
        let [_, digits] = quads(&tag, 1.0, [0.5, 1.6, 9.0]);
        let glyphs = digits.iter().map(|quad| (quad.uv[0][0], quad.color));
        let expected = [(24.0, EDGE), (56.0, EDGE), (24.0, WHITE), (56.0, WHITE)];
        assert_eq!(glyphs.collect::<Vec<_>>(), expected);
        // 13 - 12 = 1 pixel right of the middle and 6 below it.
        near(digits[2].corners[0], [0.54, 0.26, 2.508]);
        near(digits[0].corners[0], [0.58, 0.22, 2.504]);
        near(digits[3].corners[2], [0.98, -0.02, 2.508]);
    }

    #[test]
    fn only_a_jar_alembic_or_crucible_with_something_in_it_is_revealed() {
        let pos = [1, 2, 3];
        let east = [1, 0, 0];
        let mut nbt = Compound::default();
        machine::store(&mut nbt, &Jar::holding(Aspect::Fire, 37));
        let tag = revealed(warded_jar::BLOCK, pos, east, &nbt).unwrap();
        assert_eq!((tag.at, tag.face), ([1.0, 2.0, 3.0], east));
        assert_eq!(tag.aspects, list(&[(Aspect::Fire, 37)]));
        for other in ["thaumrust_3:brain_in_a_jar", "minecraft:chest"] {
            assert_eq!(revealed(other, pos, east, &nbt), None);
        }

        let mut alembic = Compound::default();
        machine::store(&mut alembic, &Alembic::holding(Aspect::Fire, 12));
        let mut held = Crucible::default();
        held.set_aspect(Aspect::Fire, 20);
        held.set_aspect(Aspect::Rock, 7);
        let mut crucible = Compound::default();
        machine::store(&mut crucible, &held);
        for (block, nbt, count) in [(alembic::BLOCK, alembic, 1), (crucible::BLOCK, crucible, 2)] {
            let tag = revealed(block, pos, east, &nbt).unwrap();
            assert_eq!((tag.at, tag.face), ([1.0, 2.4, 3.0], [0, 1, 0]));
            assert_eq!(tag.aspects.len(), count);
            // 1.5 above the foot of the block at the full size.
            let [icons, _] = quads(&tag, 0.3, [1.5, 3.0, 0.0]);
            assert!((centre(&icons[0])[1] - 3.5).abs() < 1e-5);
        }

        let mut empty = [0; 3].map(|_| Compound::default());
        machine::store(&mut empty[0], &Jar::default());
        machine::store(&mut empty[1], &Alembic::default());
        machine::store(&mut empty[2], &Crucible::default());
        let blocks = [warded_jar::BLOCK, alembic::BLOCK, crucible::BLOCK];
        for (block, nbt) in blocks.into_iter().zip(&empty) {
            assert_eq!(revealed(block, pos, east, nbt), None, "{block}");
        }
    }

    #[test]
    fn the_pickaxe_starts_the_growth_anew_half_a_block_before_the_side() {
        let mut shown = Shown {
            size: 0.3,
            drawn: None,
            found: None,
        };
        shown.find([1, 2, 3], [0, -1, 0], list(&[(Aspect::Metal, 9)]));
        assert_eq!(shown.size, 0.0);
        let (pos, tag) = shown.found.unwrap();
        assert_eq!((pos, tag.at), ([1, 2, 3], [1.0, 1.5, 3.0]));
    }
}
