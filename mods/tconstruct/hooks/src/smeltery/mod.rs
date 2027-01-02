use ex::smeltery::structure::Cell;
use mod_api::*;
use rekkit_hooks::Game;

mod casting;
mod channel;
mod controller;
mod drain;
mod faucet;
mod lava_tank;

pub use controller::client_tick;

pub const CONTROLLER: &str = "tconstruct:smeltery_controller";
pub const DRAIN: &str = "tconstruct:smeltery_drain";
pub const BRICK: &str = "tconstruct:smeltery_brick";
pub const LAVA_TANK: &str = "tconstruct:lava_tank";
pub const FAUCET: &str = "tconstruct:faucet";
pub const CASTING_TABLE: &str = "tconstruct:casting_table";
pub const CASTING_BASIN: &str = "tconstruct:casting_basin";

pub const MASTER: &str = "master";
pub const BUFFER: &str = "buffer";
pub const POUR_KEY: &str = "pour";

const AIR: &str = "minecraft:air";

pub fn register(r: &mut dyn Registrar) {
    controller::register(r);
    drain::register(r);
    lava_tank::register(r);
    faucet::register(r);
    casting::register(r);
    channel::register(r);
}

pub fn broken(host: &mut dyn ServerHost, pos: [i32; 3]) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let block = game.native_block(pos);
    if ![CONTROLLER, CASTING_TABLE, CASTING_BASIN].contains(&block.as_str()) {
        return;
    }
    for (index, slot) in game.item_slots(pos).into_iter().enumerate() {
        let Some(item) = slot else {
            continue;
        };
        let stack = game.stack(&item);
        game.set_item_slot(pos, index as u32, None);
        game.pop_resource(pos, stack);
    }
}

pub fn cell(id: &str) -> Cell {
    match id {
        AIR => Cell::Air,
        BRICK => Cell::Brick,
        DRAIN => Cell::Drain,
        LAVA_TANK => Cell::Tank,
        CONTROLLER => Cell::Controller,
        _ => Cell::Other,
    }
}

pub fn horizontal(name: &str) -> Option<([i32; 3], Direction)> {
    match name {
        "north" => Some(([0, 0, -1], Direction::South)),
        "south" => Some(([0, 0, 1], Direction::North)),
        "west" => Some(([-1, 0, 0], Direction::East)),
        "east" => Some(([1, 0, 0], Direction::West)),
        _ => None,
    }
}

pub fn facing_of(game: &Game, pos: [i32; 3]) -> Option<String> {
    game.native_block_property(pos, "facing")
}
