//! How our blocks turn with a structure (a structure block, `/place template`). The game knows them
//! only by their templates, which have no side: without this each keeps the way it stood.

use crate::guide::block_model::Orientation;

/// Every block of ours whose state has a side: `facing`, `axis`, or a guide's `facing` and `turn`.
/// Not the ladder: its template, a trapdoor, turns it.
pub const BLOCKS: [&str; 23] = [
    "autoanvil",
    "bear_trap",
    "bigbutton",
    "block_placer",
    "blockbreaker",
    "builder_guide",
    "donation_station",
    "drawingtable",
    "elevator_rotating",
    "flag",
    "grave",
    "guide",
    "imaginary",
    "paintcan",
    "paintmixer",
    "ropeladder",
    "sprinkler",
    "target",
    "trophy",
    "village_highlighter",
    "xpbottler",
    "xpdrain",
    "xpshower",
];

/// What a structure does to its blocks, seen from above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Clockwise90,
    Clockwise180,
    Counterclockwise90,
    /// North and south change places.
    LeftRight,
    /// West and east change places.
    FrontBack,
}

impl Change {
    /// Where a step in the structure leads after it.
    pub fn step(self, [x, y, z]: [i32; 3]) -> [i32; 3] {
        match self {
            Self::Clockwise90 => [-z, y, x],
            Self::Clockwise180 => [-x, y, -z],
            Self::Counterclockwise90 => [z, y, -x],
            Self::LeftRight => [x, y, -z],
            Self::FrontBack => [-x, y, z],
        }
    }
}

const SIDES: [(&str, [i32; 3]); 6] = [
    ("down", [0, -1, 0]),
    ("up", [0, 1, 0]),
    ("north", [0, 0, -1]),
    ("south", [0, 0, 1]),
    ("west", [-1, 0, 0]),
    ("east", [1, 0, 0]),
];

fn side(name: &str, change: Change) -> Option<&'static str> {
    let (_, step) = SIDES.iter().find(|(side, _)| *side == name)?;
    let step = change.step(*step);
    let (name, _) = SIDES.iter().find(|(_, side)| *side == step)?;
    Some(name)
}

fn axis(name: &str, change: Change) -> Option<&'static str> {
    let step = match name {
        "x" => [1, 0, 0],
        "z" => [0, 0, 1],
        _ => return None,
    };
    Some(if change.step(step)[0] == 0 { "z" } else { "x" })
}

/// The properties a block's state gets; `state` reads one of those it has.
pub fn turned<S: AsRef<str>>(
    state: impl Fn(&str) -> Option<S>,
    change: Change,
) -> Vec<(&'static str, &'static str)> {
    let facing = state("facing");
    if let (Some(facing), Some(turn)) = (&facing, state("turn")) {
        let stands = Orientation::of(facing.as_ref(), turn.as_ref());
        let names = stands.nearest_to(|way| change.step(way)).names();
        return names.map_or(Vec::new(), |(facing, turn)| {
            vec![("facing", facing), ("turn", turn)]
        });
    }
    let facing = facing.and_then(|name| side(name.as_ref(), change));
    let axis = state("axis").and_then(|name| axis(name.as_ref(), change));
    let facing = facing.map(|to| ("facing", to));
    facing
        .into_iter()
        .chain(axis.map(|to| ("axis", to)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::Change::*;
    use super::*;

    fn one(key: &str, value: &str, change: Change) -> Vec<(&'static str, &'static str)> {
        turned(|asked| (asked == key).then_some(value), change)
    }

    #[test]
    fn a_side_turns_as_the_games_own_do() {
        let ways = ["north", "east", "south", "west"];
        for (i, from) in ways.into_iter().enumerate() {
            let to = |change| one("facing", from, change)[0].1;
            assert_eq!(to(Clockwise90), ways[(i + 1) % 4]);
            assert_eq!(to(Clockwise180), ways[(i + 2) % 4]);
            assert_eq!(to(Counterclockwise90), ways[(i + 3) % 4]);
            let across = ways[(i + 2) % 4];
            let along_z = i % 2 == 0;
            assert_eq!(to(LeftRight), if along_z { across } else { from });
            assert_eq!(to(FrontBack), if along_z { from } else { across });
        }
        for change in [Clockwise90, Clockwise180, LeftRight, FrontBack] {
            assert_eq!(one("facing", "up", change), [("facing", "up")]);
            assert_eq!(one("facing", "down", change), [("facing", "down")]);
        }
    }

    #[test]
    fn an_axis_changes_with_a_quarter_only() {
        for (from, other) in [("x", "z"), ("z", "x")] {
            for change in [Clockwise90, Counterclockwise90] {
                assert_eq!(one("axis", from, change), [("axis", other)]);
            }
            for change in [Clockwise180, LeftRight, FrontBack] {
                assert_eq!(one("axis", from, change), [("axis", from)]);
            }
        }
        assert_eq!(one("color", "red", Clockwise90), []);
    }

    #[test]
    fn a_guide_turns_with_both_its_properties() {
        let guide = |facing, turn, change| {
            let state = |key: &str| match key {
                "facing" => Some(facing),
                "turn" => Some(turn),
                _ => None,
            };
            turned(state, change)
        };
        let floor = guide("up", "0", Clockwise90);
        assert_eq!(floor, [("facing", "up"), ("turn", "2")]);
        let wall = guide("west", "0", Clockwise90);
        assert_eq!(wall, [("facing", "north"), ("turn", "2")]);
    }

    /// A new block with a side must not be forgotten here.
    #[test]
    fn every_block_file_with_a_side_is_in_the_list() {
        let files = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/content/data/openblocks/horizon/block"
        );
        let mut sided = Vec::new();
        for file in std::fs::read_dir(files).expect("the block files") {
            let path = file.expect("a block file").path();
            let text = std::fs::read_to_string(&path).expect("a text");
            // As a property of its state; elsewhere the names stand in lists.
            let has = |key: &str| text.contains(&format!("\"{key}\": {{"));
            if has("facing") || has("axis") {
                let name = path.file_stem().expect("a name").to_string_lossy();
                sided.push(name.into_owned());
            }
        }
        sided.sort();
        assert_eq!(sided, BLOCKS);
    }
}
