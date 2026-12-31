//! The imaginary block in the world. Its state is the shape every player could touch; what one player
//! meets is `targeting` (their client's own state of it) and `walk` (the server's boxes). No model
//! draws it: `draw`.

use mod_api::*;
use ox::imaginary::block_entity::{Saved, Shape};
use ox::imaginary::rule::Drawing;
use rekkit_hooks::game::Game;

use super::{item, targeting};

pub const IMAGINARY: &str = "openblocks:imaginary";
const SOUND: &str = "openblocks:crayon.place";

const COLOUR: &str = "Color";
const INVERTED: &str = "IsInverted";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("imaginary")
        .blocks(&["imaginary"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Imaginary) {
        log::error!("{IMAGINARY}: {error:?}");
    }
}

/// A number of whatever type. The original stopped the game at a tag that is none.
pub fn number(data: &Compound, key: &str) -> Option<f64> {
    Some(match data.get(&key.into())? {
        Tag::Byte(n) => f64::from(*n),
        Tag::Short(n) => f64::from(*n),
        Tag::Int(n) => f64::from(*n),
        Tag::Long(n) => *n as f64,
        Tag::Float(bits) => f64::from(f32::from_bits(*bits)),
        Tag::Double(bits) => f64::from_bits(*bits),
        _ => return None,
    })
}

/// The `Color` of a block, a crayon or a pair of glasses.
pub fn colour(data: &Compound) -> Option<i32> {
    number(data, COLOUR).map(|colour| colour as i32)
}

pub fn drawing(data: &Compound) -> Drawing {
    Drawing {
        colour: colour(data),
        inverted: number(data, INVERTED).is_some_and(|flag| flag != 0.0),
    }
}

fn write(data: &mut Compound, drawing: Drawing) {
    data.insert(INVERTED.into(), Tag::Byte(drawing.inverted.into()));
    match drawing.colour {
        Some(colour) => data.insert(COLOUR.into(), Tag::Int(colour)),
        None => data.remove(&COLOUR.into()),
    };
}

/// Writes what the block at `pos` is into its block entity. Its form comes from its state.
pub fn save(game: &mut Game, pos: [i32; 3], drawing: Drawing) {
    let shape = game.native_block_property(pos, "shape").unwrap_or_default();
    let facing = game
        .native_block_property(pos, "facing")
        .unwrap_or_default();
    let saved = Saved::new(drawing, Shape::of(&shape), &facing);
    game.native_with_mod_block_entity(pos, |entity| {
        let data = &mut entity.nbt;
        write(data, saved.drawing());
        for key in [
            "PanelHeight",
            "LowerPanelHeight",
            "UpperPanelHeight",
            "Orientation",
        ] {
            data.remove(&key.into());
        }
        data.insert("Type".into(), Tag::Byte(saved.kind));
        let height = |height: f32| Tag::Float(height.to_bits());
        if saved.kind == 1 {
            data.insert("PanelHeight".into(), height(saved.panel));
        } else if saved.kind == 2 {
            data.insert("LowerPanelHeight".into(), height(saved.lower));
            data.insert("UpperPanelHeight".into(), height(saved.upper));
            data.insert("Orientation".into(), Tag::Byte(saved.orientation));
        }
    });
    targeting::drawn(game, pos, drawing);
}

struct Imaginary;

#[mod_api::horizon_part]
impl BlockPart for Imaginary {
    /// Placed by something other than a player's click, which `item` answers itself.
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(stack) = event.stack {
            let drawing = item::drawing(stack);
            let mut game = Game::at(host, event.level);
            save(&mut game, event.pos, drawing);
            game.sync(event.pos);
        }
    }

    fn sound_type_v2(&self, _: LevelSide, event: &mut SoundTypeV2Event) {
        // The original's own two; steps and hits are those of cloth.
        event.sound.volume = 0.5;
        event.sound.pitch = 1.0;
        event.sound.break_sound = SOUND.into();
        event.sound.place = SOUND.into();
    }

    /// `getPickBlock`: full, and in the first mode whatever the block's.
    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let BlockPos { x, y, z } = event.pos;
        let level = host.level(&event.dimension.key().to_string())?;
        let data = host.block_entity(level, [x, y, z])?.data(host)?;
        item::full(host, colour(&data))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Imaginary {
    fn block_entity(&self, side: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        // A client draws nothing until the server's data says what it is.
        if matches!(side, LevelSide::Client(_)) {
            return Some(Compound::default());
        }
        let mut data = Compound::default();
        write(&mut data, Drawing::default());
        Some(data)
    }

    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        match host {
            HostSide::Server(host) => {
                let data = event.entity.data(&*host).unwrap_or_default();
                save(&mut Game::at(host, event.level), event.pos, drawing(&data));
            }
            HostSide::Client(_) => super::draw::appeared(event.pos),
        }
    }

    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        write(&mut sent, drawing(&event.entity.nbt));
        Some(sent)
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        if event.entity.nbt.contains_key(&INVERTED.into()) {
            super::draw::draw(host, event);
        }
    }

    /// The panels of stairs are drawn half a block farther than they reach.
    fn block_entity_render_bounding_box(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockEntityRenderBoundingBoxEvent<'_>,
    ) {
        *event.bounds = [-0.5, 0.0, -0.5, 1.5, 1.0, 1.5];
    }
}
