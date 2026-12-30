//! The rotating elevator in the world. The original keeps its colour in its tile entity; here the
//! block state has it too, for a section is not drawn again when only a block entity changes.

use mod_api::*;
use ox::transport::elevator::Colour;
use ox::transport::elevator_rotating::placed_facing;
use rekkit_hooks::game::Game;

use super::elevator::{ROTATING, clicked, colour_of, picked, recolour};

pub const FACING: &str = "facing";
/// The colour's name in capitals, in the block entity's data.
const SAVED: &str = "color";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let entity = r
        .block_entity_type("elevator_rotating")
        .blocks(&["elevator_rotating"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, RotatingElevator) {
        log::error!("{ROTATING}: {error:?}");
    }
}

struct RotatingElevator;

#[mod_api::horizon_part]
impl BlockPart for RotatingElevator {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = placed_facing(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        if let Some(stack) = event.stack {
            let mut game = Game::at(host, event.level);
            paint(
                &mut game,
                event.pos,
                Colour::of_kind(crate::base::kind::of(stack)),
            );
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let (mut game, colour) = clicked(host, event.click)?;
        paint(&mut game, event.click.pos, colour);
        Some(InteractionResult::Success)
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        picked(host, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for RotatingElevator {
    fn block_entity(&self, side: LevelSide, event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let colour = match side {
            LevelSide::Server(level) => colour_of(event.state, &level.block_states()),
            _ => Colour::BLACK,
        };
        let mut nbt = Compound::default();
        nbt.insert(SAVED.into(), saved(colour));
        Some(nbt)
    }
}

/// Sets the colour in both its places. True when it had another.
pub fn paint(game: &mut Game, pos: [i32; 3], colour: Colour) -> bool {
    game.native_with_mod_block_entity(pos, |entity| {
        entity.nbt.insert(SAVED.into(), saved(colour));
    });
    recolour(game, pos, colour)
}

fn saved(colour: Colour) -> Tag {
    Tag::String(colour.name().to_uppercase().as_str().into())
}
