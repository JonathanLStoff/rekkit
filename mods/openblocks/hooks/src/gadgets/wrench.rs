//! The wrench on a block.

use mod_api::*;
use ox::gadgets::wrench::{Direction as Way, Turn, needs_sneaking, turn};
use rekkit_hooks::game::Game;

use crate::base::carries::carries_to;
use crate::guide::block_entity;

const WRENCH: &str = "openblocks:wrench";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let wrench = r.item_key(WRENCH);
    r.item_part(wrench, Wrench);
}

struct Wrench;

/// In the order of `Way`.
const FACES: [BlockFace; 6] = [
    BlockFace::Down,
    BlockFace::Up,
    BlockFace::North,
    BlockFace::South,
    BlockFace::West,
    BlockFace::East,
];

#[mod_api::horizon_part]
impl ItemPart for Wrench {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        clicked(host, event.click)
    }
}

/// The original's block can ask here too, before its own use and whether or not one sneaks.
fn clicked(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let pos = click.pos;
    let mut game = Game::new(host)?.with_player(click.player, None);
    let block = game.native_block(pos);
    if needs_sneaking(&block) && !game.is_sneaking() {
        return None;
    }
    let side = Way::ALL
        .into_iter()
        .find(|&side| side.offset() == click.hit.face)?;
    let done = turn(&block, side, |key| game.native_block_property(pos, key))?;
    let turned = match done {
        Turn::Nothing => true,
        Turn::Set(key, value) => {
            game.native_block_property(pos, key).as_deref() == Some(value)
                || game.native_set_block_property(pos, key, value)
        }
        Turn::Stand(stands) => {
            block_entity::turn(&mut game, pos, stands);
            true
        }
        Turn::Quarter { clockwise } => quarter(&mut game, pos, clockwise)?,
    };
    if !turned {
        return None;
    }
    if block == crate::redstone::bigbutton::BUTTON {
        falls_off(&mut game, pos);
    }
    // The server swings the arm: the client only knows of its own click.
    Some(InteractionResult::SuccessServer)
}

fn quarter(game: &mut Game, pos: [i32; 3], clockwise: bool) -> Option<bool> {
    let turn = if clockwise {
        StructureRotation::Clockwise90
    } else {
        StructureRotation::Counterclockwise90
    };
    let state = game.level.block_state(&*game.host, pos)?;
    let turned = game.host.block_states().rotated(state, pos, turn)?;
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let written = game.level.set_block(game.host, pos, turned, flags);
    Some(state != turned && written.unwrap_or(false))
}

/// A button turned to where no wall carries it drops at once (`breakBlockIfSideNotSolid`).
fn falls_off(game: &mut Game, pos: [i32; 3]) -> Option<()> {
    let facing = game.native_block_property(pos, "facing")?;
    let looks = |side: &Way| format!("{side:?}").eq_ignore_ascii_case(&facing);
    let facing = Way::ALL.into_iter().find(looks)?;
    let [x, y, z] = facing.opposite().offset();
    let wall = [pos[0] + x, pos[1] + y, pos[2] + z];
    if game.is_loaded(wall) && !carries_to(game, wall, FACES[facing as usize]) {
        let _ = game.level.destroy_block(game.host, pos, true, None, false);
    }
    None
}
