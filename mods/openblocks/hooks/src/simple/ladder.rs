//! The jaded ladder in the world. Its template, a trapdoor, opens it by hand and by redstone.

use std::sync::OnceLock;

use mod_api::*;
use ox::simple::ladder::{falls, placed};

use crate::base::carries::{carries, holds_trapdoor};

const LADDER: &str = "openblocks:ladder";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let ladder = r.block_key(LADDER);
    let air = r.block_key("minecraft:air");
    r.block_part(ladder, Ladder { air });
}

/// Every open state of the ladder: only an open one is climbed. `is_ladder` is asked where no game
/// is at hand to read a state's properties, so they are looked up before it, once.
static OPEN: OnceLock<Vec<BlockState>> = OnceLock::new();

pub fn player_tick_pre(host: &HostSide) {
    if OPEN.get().is_some() {
        return;
    }
    let host: &dyn Host = match host {
        HostSide::Server(host) => &**host,
        HostSide::Client(host) => &**host,
    };
    let Some(ladder) = host.block_key(LADDER) else {
        return;
    };
    let states = host.block_states();
    let mut open = Vec::new();
    for facing in ["north", "south", "west", "east"] {
        for half in ["top", "bottom"] {
            for powered in ["true", "false"] {
                for waterlogged in ["true", "false"] {
                    let state = [
                        StateConstraint::new("facing", facing),
                        StateConstraint::new("half", half),
                        StateConstraint::new("open", "true"),
                        StateConstraint::new("powered", powered),
                        StateConstraint::new("waterlogged", waterlogged),
                    ];
                    open.extend(BlockState::of(&states, ladder, &state));
                }
            }
        }
    }
    let _ = OPEN.set(open);
}

struct Ladder {
    air: BlockKey,
}

#[mod_api::horizon_part]
impl BlockPart for Ladder {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let context = &event.context;
        let clicked = context.face;
        // A click into grass hangs it on what stands behind the grass; one on a single layer of
        // snow counts as a click on its top.
        let BlockPos { x, y, z } = context.pos;
        let flat = context.replace_clicked && is_flat_snow(level, [x, y, z]);
        let state = placed(name(clicked), context.hit[1].rem_euclid(1.0))
            .filter(|_| !flat)
            .filter(|_| {
                let BlockPos { x, y, z } = context.pos;
                let back = match clicked {
                    Direction::North => [x, y, z + 1],
                    Direction::South => [x, y, z - 1],
                    Direction::West => [x + 1, y, z],
                    _ => [x - 1, y, z],
                };
                holds_trapdoor(level, back) == Some(true)
            });
        let Some(state) = state else {
            return Some(None);
        };
        let states = level.block_states();
        let placed = event
            .state
            .with(&states, "facing", state.facing)
            .and_then(|new| new.with(&states, "half", state.half));
        Some(placed.ok())
    }

    fn is_ladder(&self, _: &dyn LoopContext, event: &mut IsLadderEvent) {
        event.ladder = OPEN.get().is_some_and(|open| open.contains(&event.state));
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let side = event.direction;
        let facing = level.state_property(event.state, "facing");
        // Asked first, for it is free: this runs for every neighbour of every change.
        if !falls(facing, name(side), false) {
            return None;
        }
        let BlockPos { x, y, z } = event.neighbour_pos;
        let at = [x, y, z];
        let held = holds_trapdoor(level, at) != Some(false)
            || carries(level, at, face_of(side.opposite()));
        if !falls(facing, name(side), held) {
            return None;
        }
        BlockState::of(&level.block_states(), self.air, &[]).ok()
    }
}

fn is_flat_snow(level: &dyn LevelHost, at: [i32; 3]) -> bool {
    level.block_state(at).is_some_and(|state| {
        level.state_block(state) == Some("minecraft:snow")
            && level.state_property(state, "layers") == Some("1")
    })
}

fn name(side: Direction) -> &'static str {
    match side {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

fn face_of(side: Direction) -> BlockFace {
    match side {
        Direction::Down => BlockFace::Down,
        Direction::Up => BlockFace::Up,
        Direction::North => BlockFace::North,
        Direction::South => BlockFace::South,
        Direction::West => BlockFace::West,
        Direction::East => BlockFace::East,
    }
}
