//! The blocks that can be painted (`PaintUtils`): each becomes a canvas that keeps it. What a
//! canvas shows of the block on each side, and the number the original kept of it.

use std::sync::LazyLock;

use rekkit_core::side::Direction;

const WOODS: [&str; 13] = [
    // The original's six, in the order of their numbers.
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", // Those the game has got since.
    "mangrove", "cherry", "pale_oak", "poplar", "bamboo", "crimson", "warped",
];

/// How the sides of a block differ.
#[derive(Clone, Debug)]
enum Look {
    All(String),
    /// Its two ends along the axis, and the rest.
    Column(String, String),
    /// Top, bottom, sides.
    Upright(String, String, String),
}

#[derive(Clone, Debug)]
struct Paintable {
    block: String,
    /// `paintedBlockMeta`, where the axis is up.
    meta: i32,
    /// What is added to the number for the axes x and z.
    axes: Option<[i32; 2]>,
    look: Look,
}

fn sprite(name: &str) -> String {
    format!("minecraft:block/{name}")
}

static ALL: LazyLock<Vec<Paintable>> = LazyLock::new(|| {
    let mut all = Vec::new();
    let mut add = |block: &str, meta: i32, axes: Option<[i32; 2]>, look: Look| {
        let block = format!("minecraft:{block}");
        all.push(Paintable {
            block,
            meta,
            axes,
            look,
        });
    };
    for (block, meta) in [
        ("stone", 0),
        ("cobblestone", 0),
        ("mossy_cobblestone", 0),
        ("iron_block", 0),
        ("gold_block", 0),
        ("emerald_block", 0),
        ("lapis_block", 0),
        ("end_stone", 0),
        ("glass", 0),
        ("dirt", 0),
        ("coarse_dirt", 1),
        ("stone_bricks", 0),
        ("mossy_stone_bricks", 1),
        ("cracked_stone_bricks", 2),
        ("chiseled_stone_bricks", 3),
    ] {
        add(block, meta, None, Look::All(sprite(block)));
    }
    let upright = |top: &str, bottom: &str, sides: &str| {
        Look::Upright(sprite(top), sprite(bottom), sprite(sides))
    };
    let column = |ends: &str, sides: &str| Look::Column(sprite(ends), sprite(sides));
    let sandstone = upright("sandstone_top", "sandstone_bottom", "sandstone");
    add("sandstone", 0, None, sandstone);
    for (block, meta) in [("chiseled_sandstone", 1), ("cut_sandstone", 2)] {
        add(block, meta, None, column("sandstone_top", block));
    }
    let podzol = upright("podzol_top", "dirt", "podzol_side");
    add("podzol", 2, None, podzol);
    let quartz = column("quartz_block_top", "quartz_block_side");
    add("quartz_block", 0, None, quartz);
    let chiseled = column("chiseled_quartz_block_top", "chiseled_quartz_block");
    add("chiseled_quartz_block", 1, None, chiseled);
    let pillar = column("quartz_pillar_top", "quartz_pillar_side");
    add("quartz_pillar", 2, Some([1, 2]), pillar);
    for (number, wood) in (0..).zip(WOODS) {
        // The last two of the original's six are a second log block, numbered from 0 again. The
        // newer woods have no number.
        let (planks, log) = match number {
            0..=3 => (number, number),
            4 | 5 => (number, number - 4),
            _ => (0, 0),
        };
        let name = format!("{wood}_planks");
        add(&name, planks, None, Look::All(sprite(&name)));
        let (trunk, bark) = match wood {
            "bamboo" => continue,
            "crimson" | "warped" => ("stem", "hyphae"),
            _ => ("log", "wood"),
        };
        let trunk = format!("{wood}_{trunk}");
        let ends = column(&format!("{trunk}_top"), &trunk);
        add(&trunk, log, Some([4, 8]), ends);
        // Bark on all sides was a log of no axis.
        let look = Look::All(sprite(&trunk));
        add(&format!("{wood}_{bark}"), log + 12, None, look);
    }
    all
});

fn find(block: &str) -> Option<&'static Paintable> {
    ALL.iter().find(|paintable| paintable.block == block)
}

/// `PaintUtils.isAllowedToReplace`.
pub fn is_paintable(block: &str) -> bool {
    find(block).is_some()
}

/// Whether what covers `block` is a glass canvas.
pub fn is_glass(block: &str) -> bool {
    block == "minecraft:glass"
}

/// The number the original saves of a block (`paintedBlockMeta`), by its `axis` if it has one.
pub fn meta(block: &str, axis: Option<&str>) -> i32 {
    find(block).map_or(0, |found| {
        let more = match (found.axes, axis) {
            (Some([x, _]), Some("x")) => x,
            (Some([_, z]), Some("z")) => z,
            _ => 0,
        };
        found.meta + more
    })
}

/// The axis a block with that number has; None for a block without one.
pub fn axis(block: &str, meta: i32) -> Option<&'static str> {
    let found = find(block)?;
    let [x, z] = found.axes?;
    Some(match meta - found.meta {
        by if by == x => "x",
        by if by == z => "z",
        _ => "y",
    })
}

/// The sprite `block` has on `side`; None for one that nobody can paint, which only a command can
/// put in a canvas.
pub fn face(block: &str, meta: i32, side: Direction) -> Option<&'static str> {
    use Direction::{Down, East, North, South, Up, West};
    Some(match &find(block)?.look {
        Look::All(sprite) => sprite,
        Look::Column(ends, sides) => {
            let along = match axis(block, meta) {
                Some("x") => [West, East],
                Some("z") => [North, South],
                _ => [Down, Up],
            };
            if along.contains(&side) {
                ends
            } else {
                sides
            }
        }
        Look::Upright(top, bottom, sides) => match side {
            Up => top,
            Down => bottom,
            _ => sides,
        },
    })
}

/// Every sprite [`face`] can give, each once.
pub fn sprites() -> Vec<&'static str> {
    let mut sprites: Vec<&str> = Vec::new();
    for paintable in ALL.iter() {
        match &paintable.look {
            Look::All(all) => sprites.push(all),
            Look::Column(ends, sides) => sprites.extend([ends.as_str(), sides]),
            Look::Upright(top, bottom, sides) => sprites.extend([top.as_str(), bottom, sides]),
        }
    }
    sprites.sort_unstable();
    sprites.dedup();
    sprites
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_originals_blocks_can_be_painted_and_others_not() {
        for block in ["stone", "glass", "oak_planks", "lapis_block", "birch_log"] {
            assert!(is_paintable(&format!("minecraft:{block}")), "{block}");
        }
        for block in ["white_wool", "obsidian", "air", "grass_block", "granite"] {
            assert!(!is_paintable(&format!("minecraft:{block}")), "{block}");
        }
        assert!(!is_paintable("openblocks:canvas"));
        assert!(is_glass("minecraft:glass") && !is_glass("minecraft:stone"));
    }

    #[test]
    fn a_block_keeps_its_number_and_gets_its_axis_back() {
        assert_eq!(meta("minecraft:birch_planks", None), 2);
        assert_eq!(meta("minecraft:dark_oak_planks", None), 5);
        assert_eq!(meta("minecraft:dark_oak_log", Some("y")), 1);
        assert_eq!(meta("minecraft:oak_wood", Some("x")), 12);
        for (block, metas) in [
            ("minecraft:spruce_log", [5, 1, 9]),
            ("minecraft:quartz_pillar", [3, 2, 4]),
            ("minecraft:crimson_stem", [4, 0, 8]),
        ] {
            for (way, number) in ["x", "y", "z"].into_iter().zip(metas) {
                assert_eq!(meta(block, Some(way)), number);
                assert_eq!(axis(block, number), Some(way));
            }
        }
        assert_eq!(axis("minecraft:stone", 0), None);
        // A number only a command can write.
        assert_eq!(axis("minecraft:oak_log", 77), Some("y"));
    }

    #[test]
    fn each_side_shows_what_the_block_has_there() {
        use Direction::{Down, East, North, Up};
        let log = |meta, side| face("minecraft:oak_log", meta, side);
        let (ends, bark) = ("minecraft:block/oak_log_top", "minecraft:block/oak_log");
        assert_eq!([log(0, Up), log(0, East)], [Some(ends), Some(bark)]);
        assert_eq!([log(4, Up), log(4, East)], [Some(bark), Some(ends)]);
        assert_eq!([log(8, North), log(8, East)], [Some(ends), Some(bark)]);
        let sandstone = |side| face("minecraft:sandstone", 0, side);
        assert_eq!(sandstone(Up), Some("minecraft:block/sandstone_top"));
        assert_eq!(sandstone(Down), Some("minecraft:block/sandstone_bottom"));
        assert_eq!(sandstone(North), Some("minecraft:block/sandstone"));
        assert_eq!(face("minecraft:obsidian", 0, Up), None);
    }

    #[test]
    fn every_face_is_among_the_sprites() {
        let sprites = sprites();
        for paintable in ALL.iter() {
            for side in Direction::ALL {
                let face = face(&paintable.block, paintable.meta, side);
                assert!(face.is_some_and(|face| sprites.binary_search(&face).is_ok()));
            }
        }
    }
}
