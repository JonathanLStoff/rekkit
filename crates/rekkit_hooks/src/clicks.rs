use crate::Game;
use mod_api::*;

pub fn menu_opened(host: &mut dyn ServerHost, event: &PlayerContainerOpenEvent<'_>) {
    if let Some(game) = Game::new(host) {
        game.with_player(event.player, None).answer();
    }
}

pub fn block_goes_first(host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
    if let HostSide::Server(host) = host
        && let Some(game) = Game::new(host)
        && game.with_player(event.click.player, None).answered()
    {
        event.cancelled = true;
        *event.cancellation_result = InteractionResult::Success;
    }
    Flow::Continue
}
