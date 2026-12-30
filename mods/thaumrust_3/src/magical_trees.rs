//! Greatwood and silverwood logs and leaves: which leaves are looked at, which decay, and the silverwood's sparkle.
//!
//! The axis of a log, the light, the fuel and the drops are content; the tests below hold those numbers.
//! A leaf's state is in its block: `persistent` for one placed by hand, `decaying` for one that is to be looked
//! at at its next random tick.

use std::collections::HashSet;

pub const GREATWOOD_LOG: &str = "thaumrust_3:greatwood_log";
pub const SILVERWOOD_LOG: &str = "thaumrust_3:silverwood_log";
pub const GREATWOOD_LEAVES: &str = "thaumrust_3:greatwood_leaves";
pub const SILVERWOOD_LEAVES: &str = "thaumrust_3:silverwood_leaves";

/// How many steps through leaves a log holds, and how far around it leaves are marked when it goes.
pub const LOG_REACH: i32 = 4;
/// How far around a leaf others are marked when it goes.
pub const LEAF_REACH: i32 = 1;

/// The odds that fire takes and burns them: none is set for them.
pub const FIRE_ODDS: (i32, i32) = (0, 0);

/// A silverwood leaf sparkles in one display tick of this many.
pub const SPARKLE_ODDS: i32 = 10;

/// In rain a leaf drips in one display tick of this many.
pub const DRIP_ODDS: i32 = 15;

/// What a block is to a leaf that looks for a log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Log,
    Leaves,
    Other,
}

/// What a random tick does to a leaf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// Nothing changes.
    Leave,
    /// A log holds it: it is not looked at again until something near it goes.
    Settle,
    Decay,
}

/// A leaf at `pos` gets a random tick. `cell` tells what stands at a place.
pub fn tick(
    decaying: bool,
    persistent: bool,
    pos: [i32; 3],
    cell: impl FnMut([i32; 3]) -> Cell,
) -> Tick {
    if !decaying || persistent {
        Tick::Leave
    } else if held(pos, cell) {
        Tick::Settle
    } else {
        Tick::Decay
    }
}

/// Whether a log is within [`LOG_REACH`] steps of the leaf at `pos`, each step but the last onto a leaf.
/// The original spreads from every log inwards; from the leaf outwards it finds the same and reads less.
fn held(pos: [i32; 3], mut cell: impl FnMut([i32; 3]) -> Cell) -> bool {
    let mut seen = HashSet::from([pos]);
    let mut edge = vec![pos];
    for _ in 0..LOG_REACH {
        let mut next = Vec::new();
        for at in edge.into_iter().flat_map(beside) {
            if !seen.insert(at) {
                continue;
            }
            match cell(at) {
                Cell::Log => return true,
                Cell::Leaves => next.push(at),
                Cell::Other => {}
            }
        }
        edge = next;
    }
    false
}

fn beside([x, y, z]: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [x - 1, y, z],
        [x + 1, y, z],
        [x, y - 1, z],
        [x, y + 1, z],
        [x, y, z - 1],
        [x, y, z + 1],
    ]
}

/// Whether a leaf is marked when a log or leaf near it goes. One placed by hand is never looked at.
pub fn marks(decaying: bool, persistent: bool) -> bool {
    !decaying && !persistent
}

/// Every place of the cube that reaches `reach` around `pos`.
pub fn around([x, y, z]: [i32; 3], reach: i32) -> impl Iterator<Item = [i32; 3]> {
    let span = move || -reach..=reach;
    span().flat_map(move |dx| {
        span().flat_map(move |dy| span().map(move |dz| [x + dx, y + dy, z + dz]))
    })
}

/// The corners that must be loaded before anything is read `reach` around `pos`: one block further out.
pub fn corners([x, y, z]: [i32; 3], reach: i32) -> [[i32; 3]; 4] {
    let far = reach + 1;
    [(-far, -far), (-far, far), (far, -far), (far, far)].map(|(dx, dz)| [x + dx, y, z + dz])
}

/// Where a drop falls from the leaf at `pos`, by two draws of 0 to 1.
pub fn drip_at([x, y, z]: [i32; 3], [dx, dz]: [f32; 2]) -> [f64; 3] {
    [
        f64::from(x) + f64::from(dx),
        f64::from(y) - 0.05,
        f64::from(z) + f64::from(dz),
    ]
}

/// Where a leaf's sparkle is, by six draws of 0 to 1.
pub fn sparkle_at(pos: [i32; 3], d: [f32; 6]) -> [f64; 3] {
    std::array::from_fn(|i| f64::from(pos[i]) + 0.5 + f64::from(d[2 * i]) - f64::from(d[2 * i + 1]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// A row along x: a log at 0, leaves from 1 to `leaves`, but for the `gap`.
    fn row(leaves: i32, gap: Option<i32>) -> impl Fn([i32; 3]) -> Cell {
        move |[x, y, z]| match x {
            _ if y != 0 || z != 0 || Some(x) == gap => Cell::Other,
            0 => Cell::Log,
            1.. if x <= leaves => Cell::Leaves,
            _ => Cell::Other,
        }
    }

    #[test]
    fn a_log_holds_four_leaves_and_not_the_fifth() {
        for x in 1..=4 {
            assert_eq!(tick(true, false, [x, 0, 0], row(5, None)), Tick::Settle);
        }
        assert_eq!(tick(true, false, [5, 0, 0], row(5, None)), Tick::Decay);
    }

    #[test]
    fn a_gap_breaks_the_hold() {
        assert_eq!(tick(true, false, [2, 0, 0], row(4, Some(1))), Tick::Decay);
        assert_eq!(tick(true, false, [1, 0, 0], row(4, Some(2))), Tick::Settle);
    }

    #[test]
    fn a_log_holds_around_corners_and_not_diagonally() {
        let bent = |at: [i32; 3]| match at {
            [0, 0, 0] => Cell::Log,
            [0, 1, 0] | [1, 1, 0] | [1, 1, 1] => Cell::Leaves,
            _ => Cell::Other,
        };
        assert_eq!(tick(true, false, [1, 1, 1], bent), Tick::Settle);
        let diagonal = |at: [i32; 3]| {
            if at == [0, 0, 0] {
                Cell::Log
            } else {
                Cell::Other
            }
        };
        assert_eq!(tick(true, false, [1, 1, 0], diagonal), Tick::Decay);
    }

    #[test]
    fn only_a_marked_grown_leaf_is_looked_at() {
        let unread = |_| panic!("the world was read");
        assert_eq!(tick(false, false, [0; 3], unread), Tick::Leave);
        assert_eq!(tick(true, true, [0; 3], unread), Tick::Leave);
        assert!(marks(false, false));
        assert!(!marks(true, false));
        assert!(!marks(false, true));
    }

    #[test]
    fn a_log_marks_four_blocks_around_it_and_a_leaf_one() {
        assert_eq!(around([0; 3], LOG_REACH).count(), 9 * 9 * 9);
        assert_eq!(around([0; 3], LEAF_REACH).count(), 27);
        assert!(around([5, 6, 7], LEAF_REACH).any(|at| at == [4, 7, 6]));
        assert!(corners([0; 3], LOG_REACH).contains(&[-5, 0, 5]));
    }

    #[test]
    fn a_sparkle_is_within_a_block_of_the_middle() {
        assert_eq!(SPARKLE_ODDS, 10);
        assert_eq!(sparkle_at([1, -2, 3], [0.0; 6]), [1.5, -1.5, 3.5]);
        let at = sparkle_at([0; 3], [1.0, 0.0, 0.0, 1.0, 0.5, 0.5]);
        assert_eq!(at, [1.5, -0.5, 0.5]);
    }

    #[test]
    fn a_drop_falls_from_just_under_the_leaf() {
        assert_eq!(DRIP_ODDS, 15);
        assert_eq!(drip_at([1, 2, 3], [0.5, 0.25]), [1.5, 1.95, 3.25]);
    }

    fn content(path: &str) -> Value {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/content/data/thaumrust_3");
        let text = std::fs::read_to_string(format!("{root}/{path}.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn definition(block: &str) -> Value {
        let name = block.strip_prefix("thaumrust_3:").unwrap();
        content(&format!("horizon/block/{name}"))
    }

    #[test]
    fn hardness_light_and_fuel_are_the_originals() {
        for (block, hardness, light) in [
            (GREATWOOD_LOG, 2.5, None),
            (SILVERWOOD_LOG, 2.5, Some(7)),
            (GREATWOOD_LEAVES, 0.2, None),
            (SILVERWOOD_LEAVES, 0.2, Some(7)),
        ] {
            let properties = &definition(block)["properties"];
            assert_eq!(properties["hardness"], hardness, "{block}");
            assert_eq!(properties["light"].as_i64(), light, "{block}");
        }
        for log in [GREATWOOD_LOG, SILVERWOOD_LOG] {
            let fuel = &definition(log)["components"]["minecraft:cooking_fuel"];
            assert_eq!(fuel["burn_time"], 300, "{log}");
        }
    }

    #[test]
    fn fire_never_takes_them() {
        assert_eq!(FIRE_ODDS, (0, 0));
    }

    #[test]
    fn saplings_are_one_in_300_and_500_whatever_the_fortune() {
        for (leaves, sapling, odds) in [
            ("greatwood_leaves", "greatwood_sapling", 300.0),
            ("silverwood_leaves", "silverwood_sapling", 500.0),
        ] {
            let table = content(&format!("loot_table/blocks/{leaves}"));
            let text = table.to_string();
            assert!(!text.contains("fortune") && !text.contains("bonus"));
            let drop = &table["pools"][0]["entries"][0]["children"][1];
            assert_eq!(drop["name"], format!("thaumrust_3:{sapling}"));
            let terms = drop["condition"]["terms"].as_array().unwrap();
            let chance = terms.iter().find_map(|term| term["chance"].as_f64());
            assert!((chance.unwrap() * odds - 1.0).abs() < 1.0e-6, "{leaves}");
        }
    }
}
