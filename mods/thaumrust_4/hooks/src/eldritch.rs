pub mod altar;
pub mod dimension;
pub mod maze_build;

use mod_api::*;
use rekkit_hooks::game::Game;

pub fn tick(host: &mut dyn ServerHost) {
    maze_build::tick(host);
}

pub fn portal_step(host: &mut dyn ServerHost, event: &EntityTickPreEvent<'_>) {
    maze_build::portal_step(host, event);
}

const ALTAR: &str = "thaumrust_4:eldritch_altar";
const OBELISK: &str = "thaumrust_4:eldritch_obelisk";
const PORTAL: &str = "thaumrust_4:eldritch_portal";
const EYE: &str = "thaumrust_4:eldritch_eye";
const AIR: &str = "minecraft:air";
const EYES: &str = "eyes";
const MAX_EYES: u8 = 4;
const CRYSTAL_SOUND: &str = "thaumcraft:crystal";

pub fn register(r: &mut dyn Registrar) {
    altar::register(r);
    dimension::register(r);
    maze_build::register(r);
}

pub fn right_click_block(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let HostSide::Server(host) = host else {
        return;
    };
    let (pos, player, held, hand) = (
        event.click.pos,
        event.click.player,
        event.click.stack,
        event.click.hand,
    );
    if hand != Hand::Main {
        return;
    }
    let Some(game) = Game::new(host) else {
        return;
    };
    let mut game = game.with_player(player, held);
    if game.native_block(pos) != ALTAR || game.is_sneaking() {
        return;
    }
    if !game.held().is_some_and(|s| s.item == EYE) {
        return;
    }
    let eyes: u8 = game
        .native_block_property(pos, EYES)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if eyes >= MAX_EYES {
        return;
    }
    let next = eyes + 1;
    game.consume_held();
    game.native_set_block_property(pos, EYES, &next.to_string());
    game.sync(pos);
    game.play_sound(CRYSTAL_SOUND, centre(pos), 0.2, 1.0);
    if next == 3 {
        altar::arm(&mut game, pos);
    }
    let above = [pos[0], pos[1] + 1, pos[2]];
    if next == MAX_EYES
        && game.native_block([pos[0], pos[1] + 2, pos[2]]) == OBELISK
        && game.native_block(above) == AIR
    {
        game.set_block(above, PORTAL);
        game.sync(above);
        maze_build::request(pos);
    }
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
}

fn centre(pos: [i32; 3]) -> [f64; 3] {
    pos.map(|v| f64::from(v) + 0.5)
}
