//! The luminator (`BlockLuminator`, `TileEntityLuminator`): a lamp that hangs on the side it was
//! placed against, takes the EU of the net and burns it. The rules are in `ic2::personal`.

use super::{eu, kit};
use ic2::personal;
use mod_api::*;
use rekkit_hooks::{Entity, Game};

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key("industrialcraft_2:luminator");
    r.block_part(block, LuminatorBlock);
    let entity = r
        .block_entity_type("luminator")
        .blocks(&["luminator"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, LuminatorBlock) {
        log::error!("industrialcraft_2:luminator: {error:?}");
    }
    eu::joins(r, &entity, foot);
}

/// `canCableConnectFrom`: only from the block it hangs on.
fn foot(game: &Game, pos: [i32; 3], side: ic2::Direction) -> bool {
    let facing = game.native_block_property(pos, "facing");
    facing.as_deref() == Some(super::label(side.opposite()))
}

struct LuminatorBlock;

#[mod_api::horizon_part]
impl BlockPart for LuminatorBlock {
    /// The lamp points at the face it was clicked on, so it hangs on any side.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        Some(
            event
                .state
                .with(&states, "facing", face_name(event.context.face))
                .ok(),
        )
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for LuminatorBlock {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        kit::ticked(host, event, burn);
    }
}

/// `TileEntityLuminator#g`: it burns its EU and is lit while it has some.
fn burn(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let mut buffer = eu::load(&entity.nbt);
    buffer.capacity = personal::LUMINATOR_CAPACITY;
    buffer.max_in = personal::LUMINATOR_MAX_IN;
    buffer.energy = personal::burn(buffer.energy, game.game_time());
    kit::set_active(game, pos, buffer.energy > 0);
    eu::store(&mut entity.nbt, &buffer);
}

/// The `facing` value of a face of the block.
fn face_name(face: Direction) -> &'static str {
    match face {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}
