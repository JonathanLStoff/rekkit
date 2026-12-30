//! The research table's shape: two tables that scribing tools make into two halves, and when they turn back
//! (`BlockTable`, `ItemInkwell`). Also how a plain table lies.

use crate::bellows::Facing;

/// The plain table.
pub const TABLE: &str = "thaumrust_3:table";
/// The formed one, both halves of it.
pub const RESEARCH_TABLE: &str = "thaumrust_3:research_table";
pub const SCRIBING_TOOLS: &str = "thaumrust_3:scribing_tools";

/// The state properties: where a half's partner stands, and which half it is.
pub const FACING: &str = "facing";
pub const HALF: &str = "half";

/// The damage of the tools a broken research table gives back: one use left of 50 (`Utils#dropItems:852-862`).
pub const WORN: u32 = 49;

type Pos = [i32; 3];

/// How a table lies for a player who looks along `yaw`: only two ways, so `north` stands for south too and `east`
/// for west (`BlockTable#a:43-50`).
pub fn lies(yaw: f32) -> Facing {
    let quarter = (f64::from(yaw) * 4.0 / 360.0 + 0.5).floor();
    if quarter.rem_euclid(2.0) == 1.0 {
        Facing::East
    } else {
        Facing::North
    }
}

/// One half of a research table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Half {
    /// The clicked half, which holds the contents.
    pub main: bool,
    /// Where the other half stands.
    pub facing: Facing,
}

impl Half {
    /// From the values of [`HALF`] and [`FACING`].
    pub fn from_names(half: &str, facing: &str) -> Option<Self> {
        let main = match half {
            "main" => true,
            "other" => false,
            _ => return None,
        };
        let facing = Facing::from_name(facing)?;
        Some(Self { main, facing })
    }

    /// The half's state as `/setblock` writes it.
    pub fn state(self) -> String {
        let half = if self.main { "main" } else { "other" };
        let facing = self.facing.name();
        format!("{RESEARCH_TABLE}[{FACING}={facing},{HALF}={half}]")
    }

    /// The half that belongs to this one.
    pub fn partner(self) -> Self {
        Self {
            main: !self.main,
            facing: self.facing.opposite(),
        }
    }

    /// Where that one stands, for this half at `pos`.
    pub fn partner_pos(self, pos: Pos) -> Pos {
        self.facing.from(pos, 1)
    }

    /// Where the half with the contents stands, for this half at `pos`.
    pub fn holder(self, pos: Pos) -> Pos {
        if self.main {
            pos
        } else {
            self.partner_pos(pos)
        }
    }
}

/// The main half that scribing tools make of the table at `pos`: turned to the first table beside it, tried north,
/// south, west, east (`ItemInkwell:34-55`). `table` says whether a plain table stands at a place.
pub fn pair(pos: Pos, table: impl Fn(Pos) -> bool) -> Option<Half> {
    if !table(pos) {
        return None;
    }
    let facing = Facing::ALL
        .into_iter()
        .find(|side| table(side.from(pos, 1)))?;
    Some(Half { main: true, facing })
}

/// What stands at a place beside a half.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Half(Half),
    Other,
    /// Not loaded: no reason to turn back.
    Unknown,
}

/// Whether `half` at `pos` still has its partner; without it, it becomes a table (`BlockTable:73-96`).
pub fn stands(half: Half, pos: Pos, cell: impl Fn(Pos) -> Cell) -> bool {
    match cell(half.partner_pos(pos)) {
        Cell::Half(found) => found == half.partner(),
        Cell::Other => false,
        Cell::Unknown => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POS: Pos = [-1, 64, 7];

    #[test]
    fn a_table_lies_two_ways() {
        for yaw in [0.0, 44.9, -44.9, 180.0, -180.0, 135.1, 360.0, -720.0] {
            assert_eq!(lies(yaw), Facing::North, "{yaw}");
        }
        for yaw in [90.0, -90.0, 45.0, 134.9, 270.0, -134.9, 450.0] {
            assert_eq!(lies(yaw), Facing::East, "{yaw}");
        }
    }

    /// No shape of its own, so the full cube of its template: the top is solid.
    #[test]
    fn a_table_is_a_full_block_that_holds_nothing() {
        let file = include_str!("../../content/data/thaumrust_3/horizon/block/table.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(file["template"], "minecraft:glass");
        for key in ["shapes", "collision_shapes", "container", "menu"] {
            assert!(file.get(key).is_none(), "{key}");
        }
    }

    #[test]
    fn the_block_file_has_these_states() {
        let file = include_str!("../../content/data/thaumrust_3/horizon/block/research_table.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        let states = &file["state_properties"];
        for facing in states[FACING]["values"].as_array().unwrap() {
            for half in states[HALF]["values"].as_array().unwrap() {
                let (half, facing) = (half.as_str().unwrap(), facing.as_str().unwrap());
                let state = Half::from_names(half, facing).unwrap().state();
                let expected = format!("thaumrust_3:research_table[facing={facing},half={half}]");
                assert_eq!(state, expected);
            }
        }
        assert_eq!(Half::from_names("main", "up"), None);
        assert_eq!(Half::from_names("left", "north"), None);
    }

    #[test]
    fn tools_take_the_first_table_beside_it() {
        use Facing::{East, North, South, West};
        let around = |sides: &[Facing]| {
            let mut tables = vec![POS];
            tables.extend(sides.iter().map(|side| side.from(POS, 1)));
            pair(POS, |pos| tables.contains(&pos)).map(|half| half.facing)
        };
        assert_eq!(around(&[]), None);
        assert_eq!(around(&[East]), Some(East));
        assert_eq!(around(&[East, West]), Some(West));
        assert_eq!(around(&[East, West, South]), Some(South));
        assert_eq!(around(&[East, West, South, North]), Some(North));
        // The clicked block is no table itself.
        assert_eq!(pair(POS, |pos| pos != POS), None);
    }

    #[test]
    fn both_halves_find_the_contents_and_each_other() {
        for facing in Facing::ALL {
            let main = Half { main: true, facing };
            let other = main.partner();
            let beside = main.partner_pos(POS);
            assert_eq!(other.partner(), main);
            assert_eq!(other.partner_pos(beside), POS);
            assert_eq!(main.holder(POS), POS);
            assert_eq!(other.holder(beside), POS);

            let world = |pos| match pos {
                POS => Cell::Half(main),
                pos if pos == beside => Cell::Half(other),
                _ => Cell::Other,
            };
            assert!(stands(main, POS, world));
            assert!(stands(other, beside, world));
        }
    }

    #[test]
    fn a_half_turns_back_without_its_own_partner() {
        let main = Half {
            main: true,
            facing: Facing::East,
        };
        assert!(!stands(main, POS, |_| Cell::Other));
        assert!(!stands(main.partner(), POS, |_| Cell::Other));
        assert!(stands(main, POS, |_| Cell::Unknown));
        // Halves of other pairs do not count.
        assert!(!stands(main, POS, |_| Cell::Half(main)));
        let turned = Half {
            main: false,
            facing: Facing::North,
        };
        assert!(!stands(main, POS, |_| Cell::Half(turned)));
    }

    #[test]
    fn the_tools_come_back_with_one_use() {
        let file = include_str!("../../content/data/thaumrust_3/horizon/item/scribing_tools.json");
        let file: serde_json::Value = serde_json::from_str(file).unwrap();
        assert_eq!(file["components"]["minecraft:max_damage"], WORN + 1);
    }
}
