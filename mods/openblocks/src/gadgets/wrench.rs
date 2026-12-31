//! The wrench (`ItemWrench`): what a click on a face of a block turns it to.

pub use rekkit_core::side::Direction;

use crate::guide::block_model::Orientation;

/// What to do with the clicked block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// Give a property of its state this value.
    Set(&'static str, &'static str),
    /// Make the guide stand so.
    Stand(Orientation),
    /// Turn it a quarter about the vertical, clockwise as seen from above or the other way.
    Quarter { clockwise: bool },
    /// Take the click and leave the block as it is.
    Nothing,
}

/// Our own blocks that a tool turns (`BlockRotationMode`). The flag, the grave and the rope ladder
/// have a direction too, but refuse tools.
const TWO_WAYS: [&str; 3] = ["autoanvil", "bear_trap", "sprinkler"];
const FOUR_WAYS: [&str; 12] = [
    "bigbutton",
    "donation_station",
    "drawingtable",
    "elevator_rotating",
    "paintcan",
    "paintmixer",
    "target",
    "trophy",
    "village_highlighter",
    "xpbottler",
    "xpdrain",
    "xpshower",
];
const SIX_WAYS: [&str; 2] = ["blockbreaker", "block_placer"];
const TWELVE_WAYS: [&str; 2] = ["guide", "builder_guide"];

/// Whether the block keeps a plain click for itself (`sneakOnly`: every lever, button and chest).
pub fn needs_sneaking(block: &str) -> bool {
    block.strip_prefix("minecraft:").is_some_and(|name| {
        name == "lever" || name.ends_with("_button") || name == "chest" || name == "trapped_chest"
    })
}

/// The turn of `block` by a click on its `face`; `state` reads a property of its state. None when
/// the wrench does nothing here and the click goes on to the block.
pub fn turn(block: &str, face: Direction, state: impl Fn(&str) -> Option<String>) -> Option<Turn> {
    let quarter = match face {
        Direction::Up => Some(Turn::Quarter { clockwise: true }),
        Direction::Down => Some(Turn::Quarter { clockwise: false }),
        _ => None,
    };
    if let Some(ours) = block.strip_prefix("openblocks:") {
        let to = if SIX_WAYS.contains(&ours) {
            Turn::Set("facing", name(face))
        } else if TWELVE_WAYS.contains(&ours) {
            let stands = Orientation::of(&state("facing")?, &state("turn")?);
            Turn::Stand(stands.clicked(face.offset())?)
        } else if FOUR_WAYS.contains(&ours) {
            // Not a quarter turn by the game, which knows our blocks only as their templates.
            let to = match quarter {
                Some(_) => about(face, named(&state("facing")?)?),
                None => face,
            };
            Turn::Set("facing", name(to))
        } else if TWO_WAYS.contains(&ours) {
            let now = state("axis")?;
            let along_x = match face {
                Direction::East | Direction::West => true,
                Direction::North | Direction::South => false,
                Direction::Up | Direction::Down => now != "x",
            };
            Turn::Set("axis", if along_x { "x" } else { "z" })
        } else if ours == "ladder" && quarter.is_some() {
            // The original's ladder is a trapdoor.
            Turn::Set("facing", name(about(face, named(&state("facing")?)?)))
        } else {
            return None;
        };
        let same = matches!(to, Turn::Set(key, value) if state(key)? == value);
        return (!same).then_some(to);
    }
    let name = block.strip_prefix("minecraft:")?;
    if turns_about_any_axis(name) {
        // Turning a pushed-out piston would leave its head behind.
        if state("extended").as_deref() == Some("true") {
            return None;
        }
        let to = about(face, named(&state("facing")?)?);
        // A hopper cannot look up.
        return (name != "hopper" || to != Direction::Up)
            .then(|| Turn::Set("facing", self::name(to)));
    }
    if is_log(name) {
        let end = match state("axis")?.as_str() {
            "x" => Direction::East,
            "z" => Direction::South,
            _ => Direction::Up,
        };
        let axis = match about(face, end) {
            Direction::East | Direction::West => "x",
            Direction::North | Direction::South => "z",
            Direction::Up | Direction::Down => "y",
        };
        return Some(Turn::Set("axis", axis)).map(|turn| {
            let same =
                matches!(turn, Turn::Set(key, value) if state(key).as_deref() == Some(value));
            if same {
                Turn::Nothing
            } else {
                turn
            }
        });
    }
    let whole = !matches!(state("type").as_deref(), Some("left" | "right"));
    quarter.filter(|_| whole && turns_about_the_vertical(name))
}

/// The dispenser's kind: each turns about the clicked face.
fn turns_about_any_axis(name: &str) -> bool {
    ["dispenser", "dropper", "piston", "sticky_piston", "hopper"].contains(&name)
}

fn is_log(name: &str) -> bool {
    ["_log", "_wood", "_hyphae", "_stem"]
        .iter()
        .any(|end| name.ends_with(end))
        && name != "mushroom_stem"
}

/// What Minecraft 1.7.10's own blocks do that turn only by a click on their top or bottom (Forge's
/// `RotationHelper`), and the kinds that joined them since. Not the bed, half of which would turn,
/// nor a door, whose two halves keep their own direction today.
fn turns_about_the_vertical(name: &str) -> bool {
    const NAMES: [&str; 20] = [
        "carved_pumpkin",
        "jack_o_lantern",
        "end_portal_frame",
        "tripwire_hook",
        "cocoa",
        "rail",
        "chest",
        "trapped_chest",
        "ender_chest",
        "furnace",
        "blast_furnace",
        "smoker",
        "ladder",
        "lever",
        "repeater",
        "comparator",
        "vine",
        "brown_mushroom_block",
        "red_mushroom_block",
        "mushroom_stem",
    ];
    const ENDS: [&str; 9] = [
        "_fence_gate",
        "_rail",
        "_stairs",
        "_sign",
        "_button",
        "_trapdoor",
        "_skull",
        "_head",
        "anvil",
    ];
    name != "piston_head" && (NAMES.contains(&name) || ENDS.iter().any(|end| name.ends_with(end)))
}

/// A quarter turn of `side` about `axis`, as Forge's `ForgeDirection#getRotation`.
fn about(axis: Direction, side: Direction) -> Direction {
    use Direction::{Down, East, North, South, Up, West};
    let round = match axis {
        Up => [North, East, South, West],
        Down => [North, West, South, East],
        North => [Up, East, Down, West],
        South => [Up, West, Down, East],
        West => [Up, South, Down, North],
        East => [Up, North, Down, South],
    };
    let at = round.iter().position(|&one| one == side);
    at.map_or(side, |at| round[(at + 1) % 4])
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

fn named(side: &str) -> Option<Direction> {
    Direction::ALL.into_iter().find(|&one| name(one) == side)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned(block: &str, face: Direction, state: &[(&str, &str)]) -> Option<Turn> {
        turn(block, face, |key| {
            let found = state.iter().find(|(name, _)| *name == key);
            found.map(|(_, value)| (*value).into())
        })
    }

    const CLOCKWISE: Option<Turn> = Some(Turn::Quarter { clockwise: true });
    const BACK: Option<Turn> = Some(Turn::Quarter { clockwise: false });

    #[test]
    fn six_ways_look_at_the_click() {
        let click = |face| turned("openblocks:blockbreaker", face, &[("facing", "down")]);
        assert_eq!(click(Direction::East), Some(Turn::Set("facing", "east")));
        assert_eq!(click(Direction::Up), Some(Turn::Set("facing", "up")));
        assert_eq!(click(Direction::Down), None);
    }

    #[test]
    fn four_ways_turn_by_their_top() {
        let click = |face| turned("openblocks:target", face, &[("facing", "south")]);
        assert_eq!(click(Direction::West), Some(Turn::Set("facing", "west")));
        assert_eq!(click(Direction::South), None);
        assert_eq!(click(Direction::Up), Some(Turn::Set("facing", "west")));
        assert_eq!(click(Direction::Down), Some(Turn::Set("facing", "east")));
    }

    #[test]
    fn two_ways_have_an_axis() {
        let click = |face| turned("openblocks:bear_trap", face, &[("axis", "x")]);
        assert_eq!(click(Direction::North), Some(Turn::Set("axis", "z")));
        assert_eq!(click(Direction::East), None);
        assert_eq!(click(Direction::Up), Some(Turn::Set("axis", "z")));
    }

    #[test]
    fn a_guide_turns_about_its_top_or_gets_another() {
        let click = |block, face, facing, turn| match turned(
            block,
            face,
            &[("facing", facing), ("turn", turn)],
        ) {
            Some(Turn::Stand(stands)) => stands.names(),
            _ => None,
        };
        for block in ["openblocks:guide", "openblocks:builder_guide"] {
            let up = |face| click(block, face, "up", "0");
            assert_eq!(up(Direction::Up), Some(("up", "2")));
            assert_eq!(up(Direction::Down), Some(("up", "3")));
            assert_eq!(up(Direction::East), Some(("west", "0")));
            assert_eq!(up(Direction::West), Some(("west", "0")));
            assert_eq!(up(Direction::North), Some(("north", "0")));
            assert_eq!(up(Direction::South), Some(("north", "0")));
            let wall = |face| click(block, face, "north", "0");
            assert_eq!(wall(Direction::Up), Some(("up", "0")));
            assert_ne!(wall(Direction::North), wall(Direction::South));
        }
    }

    #[test]
    fn some_blocks_of_ours_refuse() {
        for block in ["flag", "grave", "ropeladder", "tank", "sponge"] {
            let block = format!("openblocks:{block}");
            let state = [("facing", "north")];
            assert_eq!(turned(&block, Direction::Up, &state), None);
            assert_eq!(turned(&block, Direction::East, &state), None);
        }
        let ladder = |face| turned("openblocks:ladder", face, &[("facing", "north")]);
        assert_eq!(ladder(Direction::Up), Some(Turn::Set("facing", "east")));
        assert_eq!(ladder(Direction::Down), Some(Turn::Set("facing", "west")));
        assert_eq!(ladder(Direction::East), None);
    }

    #[test]
    fn the_games_blocks_turn_by_top_and_bottom() {
        for block in ["furnace", "oak_stairs", "chest", "lever", "stone_button"] {
            let block = format!("minecraft:{block}");
            assert_eq!(turned(&block, Direction::Up, &[]), CLOCKWISE);
            assert_eq!(turned(&block, Direction::Down, &[]), BACK);
            assert_eq!(turned(&block, Direction::East, &[]), None);
        }
        for block in ["stone", "red_bed", "oak_door", "piston_head"] {
            let block = format!("minecraft:{block}");
            assert_eq!(turned(&block, Direction::Up, &[]), None);
        }
        let half = [("type", "left")];
        assert_eq!(turned("minecraft:chest", Direction::Up, &half), None);
    }

    #[test]
    fn dispensers_and_logs_turn_about_the_face() {
        let facing = |block, face, now| turned(block, face, &[("facing", now)]);
        let set = |to| Some(Turn::Set("facing", to));
        let dispenser = "minecraft:dispenser";
        assert_eq!(facing(dispenser, Direction::East, "north"), set("down"));
        assert_eq!(facing(dispenser, Direction::East, "east"), set("east"));
        assert_eq!(facing(dispenser, Direction::Up, "north"), set("east"));
        assert_eq!(facing("minecraft:hopper", Direction::East, "south"), None);
        let out = [("facing", "up"), ("extended", "true")];
        assert_eq!(turned("minecraft:piston", Direction::East, &out), None);
        let log = |face, now| turned("minecraft:oak_log", face, &[("axis", now)]);
        assert_eq!(log(Direction::East, "y"), Some(Turn::Set("axis", "z")));
        assert_eq!(log(Direction::North, "y"), Some(Turn::Set("axis", "x")));
        assert_eq!(log(Direction::Up, "y"), Some(Turn::Nothing));
    }

    #[test]
    fn four_quarters_are_a_whole_turn() {
        for axis in Direction::ALL {
            for side in Direction::ALL {
                let there = (0..4).fold(side, |side, _| about(axis, side));
                assert_eq!(there, side);
                assert_eq!(about(axis.opposite(), about(axis, side)), side);
            }
        }
    }

    #[test]
    fn levers_buttons_and_chests_want_sneaking() {
        for block in [
            "lever",
            "stone_button",
            "oak_button",
            "chest",
            "trapped_chest",
        ] {
            assert!(needs_sneaking(&format!("minecraft:{block}")));
        }
        assert!(!needs_sneaking("minecraft:ender_chest"));
        assert!(!needs_sneaking("openblocks:bigbutton"));
    }
}
