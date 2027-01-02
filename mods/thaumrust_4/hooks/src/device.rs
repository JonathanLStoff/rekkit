pub mod bore;
pub mod brain_jar;
pub mod deconstruction;
pub mod ear;
pub mod grate;
pub mod hungry_chest;
pub mod infernal_furnace;
pub mod lamp;
mod levitator;
pub mod manipulator;
pub mod mirror;
pub mod recharge;
pub mod relay;
pub mod scrubber;
pub mod spa;
pub mod transducer;
pub mod ward;

use mod_api::*;
use rekkit_hooks::Game;

pub fn register(r: &mut dyn Registrar) {
    levitator::register(r);
    lamp::register(r);
    mirror::register(r);
    ward::register(r);
    ear::register(r);
    infernal_furnace::register(r);
    grate::register(r);
    hungry_chest::register(r);
    recharge::register(r);
    relay::register(r);
    transducer::register(r);
    manipulator::register(r);
    deconstruction::register(r);
    bore::register(r);
    brain_jar::register(r);
    spa::register(r);
    scrubber::register(r);
}

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    if event.click.hand != Hand::Main {
        return;
    }
    ward::right_click(&mut *host, event);
    bore::right_click(&mut *host, event);
    ear::right_click(&mut *host, event);
    if let Some(game) = Game::new(host) {
        mirror::right_click(
            game.with_player(event.click.player, event.click.stack),
            event,
        );
    }
    if let Some(game) = Game::new(host) {
        grate::right_click(
            game.with_player(event.click.player, event.click.stack),
            event,
        );
    }
    if let Some(game) = Game::new(host) {
        recharge::right_click(
            game.with_player(event.click.player, event.click.stack),
            event,
        );
    }
    if let Some(game) = Game::new(host) {
        relay::right_click(
            game.with_player(event.click.player, event.click.stack),
            event,
        );
    }
    if let Some(game) = Game::new(host) {
        deconstruction::right_click(
            game.with_player(event.click.player, event.click.stack),
            event,
        );
    }
    if let Some(game) = Game::new(host) {
        spa::right_click(
            game.with_player(event.click.player, event.click.stack),
            event,
        );
    }
    if let Some(game) = Game::new(host) {
        brain_jar::right_click(
            game.with_player(event.click.player, event.click.stack),
            event,
        );
    }
}
