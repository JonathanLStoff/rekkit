use ex::blocks::crystal;
use mod_api::*;
use rekkit_hooks::Game;

pub const ID: &str = "mystcraft:receptacle";

fn facing_on(clicked: Direction) -> Option<&'static str> {
    Some(match clicked {
        Direction::Down => return None,
        Direction::Up => "up",
        Direction::North => "south",
        Direction::South => "north",
        Direction::East => "west",
        Direction::West => "east",
    })
}

pub(crate) fn step(facing: &str) -> Option<[i32; 3]> {
    Some(match facing {
        "up" => [0, -1, 0],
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
        let refused = event.face == [0, -1, 0] || game.native_block(event.pos) != crystal::ID;
        refused.then_some(InteractionResult::Fail)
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
        let Some(facing) = facing_on(event.context.face) else {
            return Some(None);
        };
        event.state.with(&states, "facing", facing).ok().map(Some)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    r.item_part(item, Place);
    let block = r.block_key(ID);
    r.block_part(block, Watch);
}
