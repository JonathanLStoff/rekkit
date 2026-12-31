use mod_api::Direction;
use rekkit_hooks::Game;
use tc::golem::{Amount, Golem};
use tc::trees::Pos;

const SIDE: Direction = Direction::Up;
const SOURCES: [&str; 2] = ["minecraft:water", "minecraft:lava"];

pub(super) fn source(game: &Game<'_>, pos: Pos) -> bool {
    let id = game.native_block(pos);
    SOURCES.contains(&id.as_str())
        && game.native_block_property(pos, "level").as_deref() == Some("0")
}

pub(super) fn put(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    let Some(tank) = golem.tank.clone() else {
        return;
    };
    let taken = game.fill_fluid(at, None::<Direction>, &tank.id, tank.amount as u32, true) as i32;
    let left = tank.amount - taken;
    golem.tank = (left > 0).then_some(Amount {
        amount: left,
        ..tank
    });
}

pub(super) fn gather(game: &mut Game<'_>, golem: &mut Golem, at: Pos) {
    let held = golem.tank.clone();
    let room = golem.fluid_limit() - held.as_ref().map_or(0, |t| t.amount);
    if room <= 0 {
        return;
    }
    let Some((id, _)) = game.drain_fluid(at, SIDE, room as u32, false) else {
        return;
    };
    if held.as_ref().is_some_and(|t| t.id != id) {
        return;
    }
    let Some((_, got)) = game.drain_fluid(at, SIDE, room as u32, true) else {
        return;
    };
    let total = held.map_or(0, |t| t.amount) + got as i32;
    golem.tank = Some(Amount { id, amount: total });
}
