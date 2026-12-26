//! Who placed one of our blocks (`RailcraftTileEntity#onBlockPlacedBy`). The placer's UUID is kept in the block
//! entity's own data, so it is saved with the world and goes with the block.

use mod_api::*;
use rekkit_hooks::Game;

/// The block entity data key of the placer's UUID.
const KEY: &str = "railcraft_owner";

/// Records the placer of the block just placed (`set_placed_by`). A block placed without a player keeps none.
pub fn placed(host: &mut dyn ServerHost, event: &SetPlacedByEvent<'_>) {
    let Some(owner) = event.placer.and_then(|placer| placer.uuid(&mut *host)) else {
        return;
    };
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let owner = Tag::String(owner.to_string().as_str().into());
    game.native_with_mod_block_entity(event.pos, |entity| entity.nbt.insert(KEY.into(), owner));
}

/// The placer of the block at `pos`, if one was recorded.
pub fn get(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<u128> {
    let data = host.block_entity(level, pos)?.data(host)?;
    match data.get(&KEY.into())? {
        Tag::String(owner) => owner.to_string_lossy().parse().ok(),
        _ => None,
    }
}
