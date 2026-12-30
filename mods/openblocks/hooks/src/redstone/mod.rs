//! Group `redstone` (OpenBlocks groups.md, Wave 1 row `redstone`).

pub mod bear_trap;
pub mod bigbutton;
pub mod bigbutton_screen;
pub mod target;
pub mod village_highlighter;
pub mod village_highlighter_draw;

use mod_api::*;

/// A horizontal side: its name in a block state, the side itself and the step towards it.
#[derive(Clone, Copy)]
struct Side {
    name: &'static str,
    side: Direction,
    face: BlockFace,
    step: [i32; 2],
}

const SIDES: [Side; 4] = [
    Side {
        name: "north",
        side: Direction::North,
        face: BlockFace::North,
        step: [0, -1],
    },
    Side {
        name: "south",
        side: Direction::South,
        face: BlockFace::South,
        step: [0, 1],
    },
    Side {
        name: "west",
        side: Direction::West,
        face: BlockFace::West,
        step: [-1, 0],
    },
    Side {
        name: "east",
        side: Direction::East,
        face: BlockFace::East,
        step: [1, 0],
    },
];

impl Side {
    fn named(name: &str) -> Option<Self> {
        SIDES.into_iter().find(|side| side.name == name)
    }

    fn of(direction: Direction) -> Option<Self> {
        SIDES.into_iter().find(|side| side.side == direction)
    }

    /// The side that looks at a player who looks along `yaw`.
    fn towards_player(yaw: f32) -> Self {
        let [south, west, north, east] = [1, 2, 0, 3].map(|i| SIDES[i]);
        let quarter = (yaw / 90.0).round() as i32;
        [north, east, south, west][quarter.rem_euclid(4) as usize]
    }

    fn opposite(self) -> Self {
        let [x, z] = self.step;
        let back = |side: &Self| side.step == [-x, -z];
        SIDES.into_iter().find(back).unwrap_or(self)
    }

    fn next(self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        [x + self.step[0], y, z + self.step[1]]
    }
}

/// Whether the block under `pos` carries one that stands on it (`isOnTopOfSolidBlock`).
fn on_solid(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos) -> bool {
    level.face_sturdy([x, y - 1, z], BlockFace::Up, SupportType::Full) == Some(true)
}

/// Whether the wall behind a block that looks to `facing` carries it.
fn on_wall(level: &dyn LevelHost, BlockPos { x, y, z }: BlockPos, facing: Side) -> bool {
    let wall = facing.opposite().next([x, y, z]);
    level.face_sturdy(wall, facing.face, SupportType::Full) == Some(true)
}

/// What a block turns into that lost its hold: air, which drops it (`breakBlockIfSideNotSolid`).
fn fallen(level: &dyn LevelHost, air: BlockKey) -> Option<BlockState> {
    BlockState::of(&level.block_states(), air, &[]).ok()
}

fn truth(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}
