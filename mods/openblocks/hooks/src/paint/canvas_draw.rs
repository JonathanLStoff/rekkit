//! A canvas drawn as part of the terrain: its block model shows the covered block's sprites, tinted
//! side by side, and the layers are added to the mesh of the section they lie in. Nothing of it is
//! made again before the canvas changes.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, OnceLock, PoisonError, RwLock};

use mod_api::*;
use ox::paint::Side;
use ox::paint::canvas::{self, Canvas};
use ox::paint::canvas_draw::{BARE, HOLLOW, layer, shaded, sprites, tint};
use ox::paint::canvas_glass::shows_side_to;
use ox::paint::layers::Layers;
use rekkit_hooks::game::face;

type Pos = [i32; 3];

/// A section's width.
const WIDTH: i32 = 16;

/// The blocks a mesh asks about.
#[derive(Clone, Copy)]
struct Keys {
    canvas: BlockKey,
    glass_canvas: BlockKey,
    glass: BlockKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();
static SPRITES: LazyLock<Vec<&'static str>> = LazyLock::new(sprites);

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let _ = KEYS.set(Keys {
        canvas: r.block_key(canvas::CANVAS),
        glass_canvas: r.block_key(canvas::GLASS),
        glass: r.block_key("minecraft:glass"),
    });
}

impl Keys {
    fn is_canvas(self, block: BlockKey) -> bool {
        block == self.canvas || block == self.glass_canvas
    }

    /// Whether the canvas `block` shows its side to `neighbour`.
    fn shows(self, block: BlockKey, neighbour: BlockKey) -> bool {
        let name = if neighbour == self.glass {
            "minecraft:glass"
        } else if neighbour == self.glass_canvas {
            canvas::GLASS
        } else {
            return true;
        };
        block != self.glass_canvas || shows_side_to(name)
    }
}

/// What this client draws of a canvas.
struct Look {
    /// By side: the number of its sprite in [`SPRITES`] and its tint.
    sides: [(u32, u32); 6],
    layers: [Layers; 6],
}

impl Look {
    fn of(canvas: &Canvas) -> Self {
        let sides = Side::ALL.map(|side| {
            let sprite = number(canvas.face(side).unwrap_or(BARE));
            (sprite, tint(canvas.colour(side)))
        });
        let layers = Side::ALL.map(|side| canvas.layers(side).clone());
        Self { sides, layers }
    }
}

/// The number of a sprite in [`SPRITES`].
fn number(sprite: &str) -> u32 {
    SPRITES.iter().position(|one| *one == sprite).unwrap_or(0) as u32
}

type Section = HashMap<Pos, Arc<Look>>;

/// The canvases of the client's world by the section they are in. The mesher can ask the world for
/// a block's data, but that searches a list of all of them.
static LOOKS: LazyLock<RwLock<HashMap<Pos, Arc<Section>>>> = LazyLock::new(RwLock::default);

fn section_of(pos: Pos) -> Pos {
    pos.map(|v| v.div_euclid(WIDTH))
}

/// The server sent what is on a canvas.
pub fn received(pos: Pos, canvas: &Canvas) {
    let mut looks = LOOKS.write().unwrap_or_else(PoisonError::into_inner);
    let section = looks.entry(section_of(pos)).or_default();
    Arc::make_mut(section).insert(pos, Arc::new(Look::of(canvas)));
}

/// The chunk of the canvas went out of view.
pub fn forget(pos: Pos) {
    let mut looks = LOOKS.write().unwrap_or_else(PoisonError::into_inner);
    let key = section_of(pos);
    if let Some(section) = looks.get_mut(&key) {
        Arc::make_mut(section).remove(&pos);
        if section.is_empty() {
            looks.remove(&key);
        }
    }
}

pub fn left_the_world() {
    let mut looks = LOOKS.write().unwrap_or_else(PoisonError::into_inner);
    looks.clear();
}

fn section(of: Pos) -> Option<Arc<Section>> {
    let looks = LOOKS.read().unwrap_or_else(PoisonError::into_inner);
    looks.get(&of).cloned()
}

fn look(pos: Pos) -> Option<Arc<Look>> {
    let looks = LOOKS.read().unwrap_or_else(PoisonError::into_inner);
    looks.get(&section_of(pos))?.get(&pos).cloned()
}

fn beside([x, y, z]: Pos, side: Side) -> Pos {
    let [dx, dy, dz] = side.offset();
    [x + dx, y + dy, z + dz]
}

fn side_of(side: Direction) -> Side {
    match side {
        Direction::Down => Side::Down,
        Direction::Up => Side::Up,
        Direction::North => Side::North,
        Direction::South => Side::South,
        Direction::West => Side::West,
        Direction::East => Side::East,
    }
}

fn blocks() -> Vec<String> {
    vec![canvas::CANVAS.into(), canvas::GLASS.into()]
}

/// The model tints each side by the side's own number.
pub fn register_block_tint_sources(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    let layers = Side::ALL
        .map(|side| TintLayer::Source(Arc::new(Tint(side))))
        .into();
    event.sources.register(layers, blocks());
}

struct Tint(Side);

const PLAIN: u32 = 0xFFFF_FFFF;

impl BlockTintSource for Tint {
    fn color(&self, _: &BlockState, _: &dyn BlockMetadata) -> u32 {
        PLAIN
    }

    fn color_in_world(
        &self,
        _: &BlockState,
        _: &dyn BlockMetadata,
        _: &dyn BlockAndTintGetter,
        pos: Pos,
    ) -> u32 {
        look(pos).map_or(PLAIN, |look| look.sides[self.0 as usize].1)
    }
}

pub fn register_face_sprite_pickers(event: &mut RegisterFaceSpritePickersEvent<'_>) {
    let sprites = SPRITES.iter().map(|sprite| (*sprite).to_owned()).collect();
    event.pickers.register(Arc::new(Covered), blocks(), sprites);
}

/// Shows the covered block's own sides.
struct Covered;

impl FaceSpritePicker for Covered {
    fn pick(&self, face: &PickedFace<'_>, level: &dyn BlockAndTintGetter) -> SpritePick {
        let Some(keys) = KEYS.get() else {
            return SpritePick::Keep;
        };
        let side = side_of(face.side);
        let neighbour = level.block_state(beside(face.pos, side)).block();
        if !keys.shows(face.state.block(), neighbour) {
            let (sprite, uv) = HOLLOW;
            let sprite = number(sprite);
            return SpritePick::Sprite { sprite, uv };
        }
        SpritePick::Sprite {
            sprite: look(face.pos).map_or_else(|| number(BARE), |look| look.sides[side as usize].0),
            uv: [0.0, 0.0, 1.0, 1.0],
        }
    }
}

pub fn add_section_geometry(event: &mut AddSectionGeometryEvent<'_>) {
    event.renderers.register(Arc::new(Painted));
}

/// The layers of the canvases.
struct Painted;

impl SectionGeometry for Painted {
    /// A quad has to stay in its section, and a layer lies a little before its side: at the edge of
    /// a section the next one draws it.
    fn add(&self, origin: Pos, context: &mut dyn SectionGeometryContext) {
        let Some(keys) = KEYS.get() else {
            return;
        };
        let own = section_of(origin);
        for from in std::iter::once(own).chain(Side::ALL.map(|side| beside(own, side))) {
            let Some(canvases) = section(from) else {
                continue;
            };
            for (&pos, look) in canvases.iter() {
                add(*keys, own, pos, look, context);
            }
        }
    }
}

fn add(keys: Keys, own: Pos, pos: Pos, look: &Look, context: &mut dyn SectionGeometryContext) {
    for side in Side::ALL {
        let layers = &look.layers[side as usize];
        if layers.is_empty() {
            continue;
        }
        let before = beside(pos, side);
        let level = context.level();
        let heights = level.min_y()..level.min_y() + level.height();
        let drawn_by = if heights.contains(&before[1]) {
            before
        } else {
            pos
        };
        if section_of(drawn_by) != own {
            continue;
        }
        // One that is gone is still known until its place is out of view.
        let block = level.block_state(pos).block();
        if !keys.is_canvas(block) || !keys.shows(block, level.block_state(before).block()) {
            continue;
        }
        let light = [LightLayer::Sky, LightLayer::Block]
            .map(|layer| level.brightness(layer, before).clamp(0, 15) as u8);
        let shade = level.shade(face(side));
        let at = [0, 1, 2].map(|axis| pos[axis] - own[axis] * WIDTH);
        for painted in layers.iter() {
            let Some(sprite) = painted.sprite() else {
                continue;
            };
            let (positions, uvs) = layer(at, side, painted.rotation());
            let quad = SectionQuad {
                positions,
                uvs,
                color: shaded(painted.seen_colour(), shade),
                light,
                translucent: false,
            };
            if !context.add(sprite, quad) {
                return;
            }
        }
    }
}
