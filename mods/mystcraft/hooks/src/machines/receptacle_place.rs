use ex::blocks::crystal;
use mod_api::*;
use rekkit_hooks::Game;

pub const ID: &str = "mystcraft:receptacle";

fn name_of(side: Direction) -> &'static str {
    match side {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::East => "east",
        Direction::West => "west",
    }
}

pub(crate) fn step(facing: &str) -> Option<[i32; 3]> {
    Some(match facing {
        "down" => [0, -1, 0],
        "up" => [0, 1, 0],
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "east" => [1, 0, 0],
        "west" => [-1, 0, 0],
        _ => return None,
    })
}

struct Place;

#[mod_api::horizon_part]
impl ItemPart for Place {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let Some(game) = Game::new(host) else {
            return Some(InteractionResult::Fail);
        };
        (game.native_block(event.pos) != crystal::ID).then_some(InteractionResult::Fail)
    }
}

struct Watch;

#[mod_api::horizon_part]
impl BlockPart for Watch {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let states = level.block_states();
        let facing = name_of(event.context.face.opposite());
        event.state.with(&states, "facing", facing).ok().map(Some)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    r.item_part(item, Place);
    let block = r.block_key(ID);
    r.block_part(block, Watch);
}
