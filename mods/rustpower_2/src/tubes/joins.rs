//! Which sides of a tube join what is beside it, and who may pass whom: `TubeLib.isConSide`,
//! `TubeLib.isCompatible` and the paint of `TileTube`.

use crate::Direction;

/// The paints in the original's order; a tube keeps 1 + the index, 0 unpainted.
pub const PAINTS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// The connection class of anything that takes items but is no tube.
pub const PLAIN: u8 = 0;
const ACCELERATOR: u8 = 17;
const MAGTUBE: u8 = 18;

/// A tube's paint number from its `paint` state.
pub fn paint_number(name: &str) -> u8 {
    let at = PAINTS.iter().position(|p| *p == name);
    at.map_or(0, |i| i as u8 + 1)
}

fn is_tube(name: &str) -> bool {
    matches!(
        name,
        "pneumatic_tube"
            | "redstone_tube"
            | "restrictor_tube"
            | "frame_tube"
            | "frame_redstone_tube"
    )
}

/// `getTubeConClass`: of a tube or an accelerator, None for anything else.
pub fn class(block: &str, paint: u8) -> Option<u8> {
    match block.strip_prefix("rustpower_2:")? {
        "accelerator" => Some(ACCELERATOR),
        "magtube" => Some(MAGTUBE + paint),
        name if is_tube(name) => Some(paint),
        _ => None,
    }
}

/// `TubeLib.isCompatible`: unpainted joins painted, the same paint joins itself, and an
/// accelerator is the only way between common tubes and magtubes.
pub fn compatible(a: u8, b: u8) -> bool {
    let (a, b) = (a.min(b), a.max(b));
    a == b
        || match a {
            PLAIN => b <= ACCELERATOR,
            1..=16 => b == ACCELERATOR,
            ACCELERATOR => true,
            MAGTUBE => true,
            _ => false,
        }
}

/// Whether a tube of class `mine` joins the mod's block `other` on that block's `side`, where
/// `state` reads its properties. None for a block that is not the mod's.
pub fn joins(
    mine: u8,
    other: &str,
    side: Direction,
    state: impl Fn(&str) -> Option<String>,
) -> Option<bool> {
    let name = other.strip_prefix("rustpower_2:")?;
    let front = state("facing").and_then(|f| Direction::ALL.into_iter().find(|d| named(*d) == f));
    let front = front.unwrap_or(Direction::North);
    let back = opposite(front);
    let theirs = class(other, paint_number(&state("paint").unwrap_or_default()));
    let open = match name {
        "accelerator" | "transposer" | "sorting_machine" | "sortron" => {
            side == front || side == back
        }
        "block_breaker" => side == back,
        "deployer" | "assembler" | "manager" => side != front,
        "filter" | "retriever" | "regulator" | "item_detector" | "ejector" | "relay" => true,
        "alloy_furnace"
        | "blulectric_furnace"
        | "blulectric_alloy_furnace"
        | "buffer"
        | "buffer_chest"
        | "project_table"
        | "charging_bench"
        | "battery_box" => true,
        _ => theirs.is_some(),
    };
    Some(open && compatible(mine, theirs.unwrap_or(PLAIN)))
}

/// The arm an accelerator shows towards `other`, at whose side `side` it is (`TileAccel.recache`).
pub fn arm(
    other: &str,
    side: Direction,
    state: impl Fn(&str) -> Option<String> + Copy,
) -> &'static str {
    if joins(MAGTUBE, other, side, state) == Some(true) {
        "magtube"
    } else if joins(PLAIN, other, side, state) == Some(true) {
        "tube"
    } else {
        "none"
    }
}

/// `TileTube.tubeItemCanEnter`: a tagged item only enters unpainted tubes and its own colour's.
pub fn lets_in(paint: u8, item: u8) -> bool {
    paint == 0 || item == 0 || paint == item
}

/// A direction as block states spell it.
pub fn named(d: Direction) -> &'static str {
    match d {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

fn opposite(d: Direction) -> Direction {
    match d {
        Direction::Down => Direction::Up,
        Direction::Up => Direction::Down,
        Direction::North => Direction::South,
        Direction::South => Direction::North,
        Direction::West => Direction::East,
        Direction::East => Direction::West,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn join(mine: u8, other: &str, side: Direction, state: &[(&str, &str)]) -> Option<bool> {
        let read = |key: &str| state.iter().find(|s| s.0 == key).map(|s| s.1.to_string());
        joins(mine, other, side, read)
    }

    #[test]
    fn a_tube_in_a_frame_is_a_tube() {
        let tube = "rustpower_2:frame_tube";
        assert_eq!(class(tube, 3), Some(3));
        assert_eq!(join(PLAIN, tube, Direction::Up, &[]), Some(true));
        assert_eq!(
            join(2, tube, Direction::Up, &[("paint", "white")]),
            Some(false)
        );
        assert_eq!(class("rustpower_2:frame", 0), None);
    }

    #[test]
    fn paints_only_join_their_own_and_unpainted() {
        let tube = "rustpower_2:pneumatic_tube";
        let (red, blue) = (paint_number("red"), paint_number("blue"));
        assert_eq!((red, blue, paint_number("none")), (15, 12, 0));
        let side = Direction::Up;
        assert_eq!(join(0, tube, side, &[("paint", "red")]), Some(true));
        assert_eq!(join(red, tube, side, &[("paint", "red")]), Some(true));
        assert_eq!(join(blue, tube, side, &[("paint", "red")]), Some(false));
        // A painted tube still serves machines.
        assert_eq!(join(red, "rustpower_2:buffer", side, &[]), Some(true));
        assert!(lets_in(0, red) && lets_in(red, 0) && lets_in(red, red));
        assert!(!lets_in(red, blue));
    }

    #[test]
    fn magtubes_meet_other_tubes_only_through_an_accelerator() {
        let side = Direction::North;
        let mag = class("rustpower_2:magtube", 0).unwrap();
        assert_eq!(
            join(mag, "rustpower_2:pneumatic_tube", side, &[]),
            Some(false)
        );
        assert_eq!(join(0, "rustpower_2:magtube", side, &[]), Some(false));
        assert_eq!(join(mag, "rustpower_2:buffer", side, &[]), Some(false));
        let facing = [("facing", "south")];
        assert_eq!(
            join(mag, "rustpower_2:accelerator", side, &facing),
            Some(true)
        );
        assert_eq!(
            join(0, "rustpower_2:accelerator", side, &facing),
            Some(true)
        );
        let across = Direction::East;
        assert_eq!(
            join(0, "rustpower_2:accelerator", across, &facing),
            Some(false)
        );
        let painted = [("paint", "red")];
        assert_eq!(join(mag, "rustpower_2:magtube", side, &painted), Some(true));
        let blue = class("rustpower_2:magtube", paint_number("blue")).unwrap();
        assert_eq!(
            join(blue, "rustpower_2:magtube", side, &painted),
            Some(false)
        );
    }

    #[test]
    fn machines_join_on_the_sides_the_original_opens() {
        let facing = [("facing", "north")];
        let on = |block, side| join(0, block, side, &facing).unwrap();
        assert!(on("rustpower_2:transposer", Direction::North));
        assert!(on("rustpower_2:transposer", Direction::South));
        assert!(!on("rustpower_2:transposer", Direction::Up));
        assert!(on("rustpower_2:block_breaker", Direction::South));
        assert!(!on("rustpower_2:block_breaker", Direction::North));
        assert!(on("rustpower_2:deployer", Direction::Up));
        assert!(!on("rustpower_2:deployer", Direction::North));
        assert!(!on("rustpower_2:marble", Direction::Up));
        assert_eq!(join(0, "minecraft:chest", Direction::Up, &[]), None);
    }
}
