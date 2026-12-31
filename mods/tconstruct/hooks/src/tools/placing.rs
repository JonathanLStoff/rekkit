use super::tool_kind;
use mod_api::*;
use rekkit_hooks::Game;

const LAST_HOTBAR: usize = 8;

fn direction_of(face: [i32; 3]) -> Option<Direction> {
    Some(match face {
        [0, 1, 0] => Direction::Up,
        [0, -1, 0] => Direction::Down,
        [0, 0, -1] => Direction::North,
        [0, 0, 1] => Direction::South,
        [-1, 0, 0] => Direction::West,
        [1, 0, 0] => Direction::East,
        _ => return None,
    })
}

pub fn use_on(host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    tool_kind(&*host, event.stack)?;
    let player = host.player(event.player)?;
    if !matches!(
        player.game_mode(&*host),
        Some(GameMode::Survival | GameMode::Creative)
    ) {
        return None;
    }
    let selected = player.selected_slot(&*host)?;
    let next = if selected >= LAST_HOTBAR {
        0
    } else {
        selected + 1
    };
    let direction = direction_of(event.face)?;
    let mut game = Game::new(host)?.with_player(event.player, None);
    let held = game.slot(next)?;
    if held.count == 0 {
        return None;
    }
    let mut one = held.clone();
    one.count = 1;
    let item = game.engine(&one)?;
    if !matches!(
        game.level
            .use_item_on_block(game.host, event.pos, item, direction),
        Ok(InteractionResult::Success)
    ) {
        return None;
    }
    if !game.is_creative() {
        let rest = (held.count > 1).then(|| {
            let mut left = held.clone();
            left.count = held.count - 1;
            left
        });
        game.set_slot(next, rest.as_ref());
    }
    Some(InteractionResult::Success)
}
