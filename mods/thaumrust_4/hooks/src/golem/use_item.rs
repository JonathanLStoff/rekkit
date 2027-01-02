use mod_api::*;
use rekkit_hooks::Game;
use tc::golem::{Golem, Stack};
use tc::trees::Pos;

use super::act;

const LEFT: u8 = 1 << 1;

pub(super) fn click(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    let Some(held) = golem.carried.clone() else {
        return;
    };
    if golem.toggles & LEFT != 0 {
        let drops = game.block_drops(at);
        if game
            .level
            .destroy_block(game.host, at, false, None, false)
            .is_ok()
        {
            for drop in drops {
                game.pop_resource(at, drop);
            }
        }
        return;
    }
    let one = Stack {
        count: 1,
        ..held.clone()
    };
    let Some(item) = game.engine(&act::engine_of(&one)) else {
        return;
    };
    let face = act::face_of(golem, at);
    if !matches!(
        game.level.use_item_on_block(game.host, at, item, face),
        Ok(InteractionResult::Success)
    ) {
        return;
    }
    golem.carried = (held.count > 1).then(|| Stack {
        count: held.count - 1,
        ..held
    });
}
