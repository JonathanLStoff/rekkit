use mod_api::*;
use xl::quarter::{Axis, Corner, Dir, axis_for_face, place_corner};

pub const NAMESPACE: &str = "rustybiomes_xl:";
pub const NAMES: [&str; 3] = ["redwood_quarter_log", "fir_quarter_log", "oak_quarter_log"];

pub fn full_id(name: &str) -> String {
    format!("{NAMESPACE}{name}")
}

fn offset(dir: Dir) -> [i32; 3] {
    match dir {
        Dir::Up => [0, 1, 0],
        Dir::Down => [0, -1, 0],
        Dir::North => [0, 0, -1],
        Dir::South => [0, 0, 1],
        Dir::East => [1, 0, 0],
        Dir::West => [-1, 0, 0],
    }
}

fn neighbour(
    level: &dyn LevelHost,
    pos: [i32; 3],
    dir: Dir,
    id: &str,
    axis: Axis,
) -> Option<Corner> {
    let o = offset(dir);
    let state = level.block_state([pos[0] + o[0], pos[1] + o[1], pos[2] + o[2]])?;
    if level.state_block(state)? != id || level.state_property(state, "axis")? != axis.name() {
        return None;
    }
    Corner::parse(level.state_property(state, "corner")?)
}

fn corner_for_placement(
    level: &dyn LevelHost,
    pos: [i32; 3],
    id: &str,
    face: Dir,
) -> (Axis, Corner) {
    let axis = axis_for_face(face);
    (
        axis,
        place_corner(axis, |dir| neighbour(level, pos, dir, id, axis)),
    )
}

fn dir_of(face: Direction) -> Dir {
    match face {
        Direction::Down => Dir::Down,
        Direction::Up => Dir::Up,
        Direction::North => Dir::North,
        Direction::South => Dir::South,
        Direction::West => Dir::West,
        Direction::East => Dir::East,
    }
}

pub struct Quarter(pub String);

#[mod_api::horizon_part]
impl BlockPart for Quarter {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let BlockPos { x, y, z } = event.context.pos;
        let states = level.block_states();
        let (axis, corner) =
            corner_for_placement(level, [x, y, z], &self.0, dir_of(event.context.face));
        let state = event.state.with(&states, "axis", axis.name()).ok()?;
        let state = state.with(&states, "corner", corner.name()).ok()?;
        Some(Some(state))
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    for name in NAMES {
        let id = full_id(name);
        let block = registrar.block_key(&id);
        registrar.block_part(block, Quarter(id));
    }
}
