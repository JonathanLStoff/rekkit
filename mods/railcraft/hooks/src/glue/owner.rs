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

/// Turns the block just placed up or down when its placer stands close and looks from above or below
/// (`MiscTools#getSideClosestToPlayer`); the level directions come from `state_for_placement`.
pub fn face_vertical(host: &mut dyn ServerHost, event: &SetPlacedByEvent<'_>) {
    let Some([x, y, z]) = event.placer.and_then(|placer| placer.position(&*host)) else {
        return;
    };
    let [bx, by, bz] = event.pos.map(f64::from);
    if (x - bx).abs() >= 2.0 || (z - bz).abs() >= 2.0 {
        return;
    }
    let eye = y + 1.82;
    let side = if eye - by > 2.0 {
        "up"
    } else if by - eye > 0.0 {
        "down"
    } else {
        return;
    };
    if let Some(mut game) = Game::new(host) {
        game.native_set_block_property(event.pos, "facing", side);
    }
}

/// The placer of the block at `pos`, if one was recorded.
pub fn get(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<u128> {
    in_data(&host.block_entity(level, pos)?.data(host)?)
}

/// The placer in a block entity's data. A block's own tick must use this: `get` finds no entity there.
pub fn in_data(data: &Compound) -> Option<u128> {
    match data.get(&KEY.into())? {
        Tag::String(owner) => owner.to_string_lossy().parse().ok(),
        _ => None,
    }
}
