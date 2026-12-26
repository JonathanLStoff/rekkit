//! Switch and wye tracks (`TrackSwitchBase`, `TrackSwitch`, `TrackWye`). Sides are the tile's own:
//! north is -z, south is +z, east is +x, west is -x.
//!
//! A switch's base is straight on its axis. Thrown, it connects one end to a branch: the input end
//! is south, or north when reversed, and the branch is east or west by the mirror. A wye is always a
//! corner: it joins its one input to either of the two ends on its axis, by the thrown state.

use serde::{Deserialize, Serialize};

/// `TrackSwitchBase.SPRING_DURATION`: ticks a lock or a spring holds.
pub const HOLD_TICKS: u8 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    North,
    South,
    East,
    West,
}

impl Side {
    pub fn opposite(self) -> Side {
        match self {
            Side::North => Side::South,
            Side::South => Side::North,
            Side::East => Side::West,
            Side::West => Side::East,
        }
    }

    /// The step from a tile to its neighbour on this side.
    pub fn step(self) -> [i32; 3] {
        match self {
            Side::North => [0, 0, -1],
            Side::South => [0, 0, 1],
            Side::East => [1, 0, 0],
            Side::West => [-1, 0, 0],
        }
    }
}

/// What a switch or wye tile is: its kind, its axis and its flags (its block state).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Set {
    pub wye: bool,
    pub north_south: bool,
    pub reversed: bool,
    pub mirrored: bool,
}

/// The two sides the track connects now. `switched` is `TrackSwitchBase#isSwitched`.
pub fn route(set: Set, switched: bool) -> [Side; 2] {
    use Side::*;
    let Set {
        wye,
        north_south,
        reversed,
        mirrored,
    } = set;
    match (wye, north_south, switched) {
        // `TrackSwitch#getBasicRailMetadata` when not thrown: straight on the axis.
        (false, true, false) => [North, South],
        (false, false, false) => [East, West],
        // Thrown: input at south (north if reversed), branch east or west by the mirror.
        (false, true, true) => match (mirrored, reversed) {
            (false, false) => [East, South],
            (false, true) => [East, North],
            (true, false) => [West, North],
            (true, true) => [West, South],
        },
        (false, false, true) => match (mirrored, reversed) {
            (false, false) => [West, South],
            (false, true) => [East, South],
            (true, false) => [East, North],
            (true, true) => [West, North],
        },
        // `TrackWye#getBasicRailMetadata`: no reverse; thrown or not, one end is shared.
        (true, true, false) => {
            if mirrored {
                [West, South]
            } else {
                [East, North]
            }
        }
        (true, true, true) => {
            if mirrored {
                [West, North]
            } else {
                [East, South]
            }
        }
        (true, false, false) => {
            if mirrored {
                [West, North]
            } else {
                [East, South]
            }
        }
        (true, false, true) => {
            if mirrored {
                [East, North]
            } else {
                [West, South]
            }
        }
    }
}

/// Whether a route runs straight through (its two sides are opposite).
pub fn straight(route: [Side; 2]) -> bool {
    route[0].opposite() == route[1]
}

/// The rail shape name of a route, as the block states and `gen_tracks.py` name them.
pub fn shape_name(route: [Side; 2]) -> &'static str {
    use Side::*;
    match (route[0], route[1]) {
        (North, South) | (South, North) => "north_south",
        (East, West) | (West, East) => "east_west",
        (South, East) | (East, South) => "south_east",
        (South, West) | (West, South) => "south_west",
        (North, West) | (West, North) => "north_west",
        _ => "north_east",
    }
}

/// The side a cart reaches to lock the switch: `TrackSwitch#shouldLockSwitch` and
/// `TrackWye#shouldLockSwitch`.
pub fn lock_side(set: Set) -> Side {
    match (set.wye, set.north_south) {
        (false, true) if set.reversed != set.mirrored => Side::South,
        (false, true) => Side::North,
        (false, false) if set.reversed == set.mirrored => Side::East,
        (false, false) => Side::West,
        (true, false) if set.mirrored => Side::West,
        (true, false) => Side::East,
        (true, true) if set.mirrored => Side::South,
        (true, true) => Side::North,
    }
}

/// The side a cart reaches to spring the switch back: `TrackSwitch#shouldSpringSwitch` and
/// `TrackWye#shouldSpringSwitch`.
pub fn spring_side(set: Set) -> Side {
    match (set.wye, set.north_south) {
        (false, true) if set.mirrored => Side::West,
        (false, true) => Side::East,
        (false, false) if set.mirrored => Side::North,
        (false, false) => Side::South,
        (true, false) if set.mirrored => Side::East,
        (true, false) => Side::West,
        (true, true) if set.mirrored => Side::North,
        (true, true) => Side::South,
    }
}

/// `TrackSwitchBase#onBlockPlaced`: a switch between rails on both sides of its axis turns to the
/// other axis; its mirror is set by the rail on the side it looks at. `rail` says whether a rail is
/// at each side (east, west, north, south). Returns (north-south, mirrored).
pub fn placed(north_south: bool, rail: [bool; 4]) -> (bool, bool) {
    let [east, west, north, south] = rail;
    let north_south = if north_south {
        !(east && west)
    } else {
        north && south
    };
    let mirrored = if north_south { west } else { north };
    (north_south, mirrored)
}

/// `TrackSwitchBase#updateEntity`: the lock and the spring, in ticks, from the carts at their points.
/// Their timing is a countdown of `HOLD_TICKS`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Throw {
    pub locked: u8,
    pub sprung: u8,
}

impl Throw {
    /// One tick: `lock_here` and `spring_here` say whether a cart is at each point now.
    pub fn tick(&mut self, lock_here: bool, spring_here: bool) {
        self.locked = self.locked.saturating_sub(1);
        if lock_here {
            self.locked = HOLD_TICKS;
        }
        self.sprung = self.sprung.saturating_sub(1);
        if self.locked == 0 && spring_here {
            self.sprung = HOLD_TICKS;
        }
    }

    /// `TrackSwitchBase#isSwitched`: a lock holds the switch as it was; a spring throws it back.
    pub fn switched(&self, thrown: bool) -> bool {
        self.locked == 0 && (thrown || self.sprung > 0)
    }
}
