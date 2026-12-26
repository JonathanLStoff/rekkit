//! Which way a rail runs, by the name of its shape.

pub type Pos = [i32; 3];

/// The two tiles a straight rail leads to, forward (east or north) first; None for a curve.
pub fn ends(shape: &str) -> Option<[Pos; 2]> {
    Some(match shape {
        "north_south" => [[0, 0, -1], [0, 0, 1]],
        "east_west" => [[1, 0, 0], [-1, 0, 0]],
        "ascending_north" => [[0, 1, -1], [0, 0, 1]],
        "ascending_south" => [[0, 0, -1], [0, 1, 1]],
        "ascending_east" => [[1, 1, 0], [-1, 0, 0]],
        "ascending_west" => [[1, 0, 0], [-1, 1, 0]],
        _ => return None,
    })
}

/// The tiles where the rail that leads by `step` may go on: a flat end also leads down a slope.
pub fn next(pos: Pos, step: Pos) -> [Pos; 2] {
    let at = [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]];
    [at, [at[0], at[1] - 1, at[2]]]
}

/// `TrackInstanceBase#testPower`: whether redstone reaches the track at `pos`, on itself or up to `reach`
/// tiles along the same track. `rail` gives a tile's shape and whether it has a signal itself, or None
/// for any other block.
pub fn powered(pos: Pos, reach: u8, rail: &impl Fn(Pos) -> Option<(String, bool)>) -> bool {
    let Some((shape, signal)) = rail(pos) else {
        return false;
    };
    let Some(own) = ends(&shape).filter(|_| !signal) else {
        return signal;
    };
    (0..2).any(|way| {
        let (mut pos, mut step) = (pos, own[way]);
        for _ in 0..reach {
            let found = next(pos, step).into_iter();
            let Some((at, shape, signal)) = found
                .filter_map(|at| rail(at).map(|(shape, signal)| (at, shape, signal)))
                .next()
            else {
                return false;
            };
            let same_axis = |ends: &[Pos; 2]| (ends[0][0] == 0) == (own[0][0] == 0);
            let Some(ends) = ends(&shape).filter(same_axis) else {
                return false;
            };
            if signal {
                return true;
            }
            (pos, step) = (at, ends[way]);
        }
        false
    })
}

/// What a tile is, for the suspended track's support rule. `Unloaded` is a tile whose chunk is not loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Unloaded,
    Air,
    Track,
    /// Any other block, and whether its top is solid.
    Block {
        solid_top: bool,
    },
}

/// The way a flat track runs: north-south along z, east-west along x.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orient {
    NorthSouth,
    EastWest,
}

fn below(pos: Pos) -> Pos {
    [pos[0], pos[1] - 1, pos[2]]
}

/// The two tiles beside `pos` along the track.
fn sides(pos: Pos, orient: Orient) -> [Pos; 2] {
    match orient {
        Orient::NorthSouth => [[pos[0], pos[1], pos[2] + 1], [pos[0], pos[1], pos[2] - 1]],
        Orient::EastWest => [[pos[0] + 1, pos[1], pos[2]], [pos[0] - 1, pos[1], pos[2]]],
    }
}

/// `TrackSuspended#isSupportedBelow`: an unloaded tile counts as supported; a track needs a solid top
/// under it.
fn supported_below(world: &impl Fn(Pos) -> Cell, pos: Pos) -> bool {
    match world(pos) {
        Cell::Unloaded => true,
        Cell::Track => matches!(world(below(pos)), Cell::Block { solid_top: true }),
        _ => false,
    }
}

/// `TrackSuspended#isSupportedRail`: the track at `pos` is held from below, or from below one of its sides.
fn supported_rail(world: &impl Fn(Pos) -> Cell, pos: Pos, orient: Orient) -> bool {
    world(pos) == Cell::Track
        && (supported_below(world, pos)
            || sides(pos, orient)
                .iter()
                .any(|&s| supported_below(world, s)))
}

/// `TrackSuspended#isSupported`: the track at `pos` is held, by itself or by a track beside it.
pub fn supported(world: &impl Fn(Pos) -> Cell, pos: Pos, orient: Orient) -> bool {
    supported_rail(world, pos, orient)
        || sides(pos, orient)
            .iter()
            .any(|&s| supported_rail(world, s, orient))
}

/// Whether a suspended track may be placed at `pos`: with track beside it in either direction, or a solid
/// block below (`TrackSuspended#canPlaceRailAt`).
pub fn suspended_may_place(world: &impl Fn(Pos) -> Cell, pos: Pos) -> bool {
    let held = supported(world, pos, Orient::NorthSouth) || supported(world, pos, Orient::EastWest);
    held || matches!(world(below(pos)), Cell::Block { solid_top: true })
}

/// `TrackDisposal#canPlaceRailAt`: only over air (an unloaded tile reads as air), and then the suspended rule.
pub fn disposal_may_place(world: &impl Fn(Pos) -> Cell, pos: Pos) -> bool {
    matches!(world(below(pos)), Cell::Air | Cell::Unloaded) && suspended_may_place(world, pos)
}
