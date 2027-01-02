use rekkit_core::side::Direction as Side;
use rekkit_hooks::{Game, eu};

pub fn send(game: &mut Game, pos: [i32; 3], packet: i32) -> i32 {
    let mut left = packet;
    for side in Side::ALL {
        left -= eu::give(game, pos, &[side], left);
    }
    packet - left
}

pub fn connect(game: &mut Game, pos: [i32; 3], joined: impl Fn(&mut Game, [i32; 3], Side) -> bool) {
    for side in Side::ALL {
        let want = flag(joined(game, pos, side));
        if game.native_block_property(pos, face_key(side)).as_deref() != Some(want) {
            game.native_set_block_property(pos, face_key(side), want);
        }
    }
}

pub fn active(game: &mut Game, pos: [i32; 3], on: bool) {
    let want = flag(on);
    if game.native_block_property(pos, "active").as_deref() != Some(want) {
        game.native_set_block_property(pos, "active", want);
    }
}

fn flag(on: bool) -> &'static str {
    if on { "true" } else { "false" }
}

fn face_key(side: Side) -> &'static str {
    match side {
        Side::Down => "down",
        Side::Up => "up",
        Side::North => "north",
        Side::South => "south",
        Side::West => "west",
        Side::East => "east",
    }
}
