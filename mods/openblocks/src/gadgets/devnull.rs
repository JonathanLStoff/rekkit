const DEEPEST: usize = 6;
const OVERFLOW: usize = 6;

pub fn depth<T>(stack: T, inside: impl Fn(&T) -> Option<Option<T>>) -> usize {
    let mut depth = 1;
    let mut now = stack;
    while depth < 512 {
        match inside(&now) {
            None => break,
            Some(None) => return depth + 1,
            Some(Some(next)) => {
                depth += 1;
                now = next;
            }
        }
    }
    depth
}

pub fn pickup_pitch([a, b]: [f32; 2]) -> f32 {
    ((a - b) * 0.7 + 1.0) * 2.0
}

pub fn fits(depth: usize) -> bool {
    depth <= DEEPEST
}

pub fn overflows(depth: usize) -> bool {
    depth >= OVERFLOW
}

pub fn is_placed(block: &str) -> bool {
    const OWN_ITEM: [&str; 24] = [
        "redstone_wire",
        "tripwire",
        "repeater",
        "comparator",
        "cake",
        "cauldron",
        "brewing_stand",
        "flower_pot",
        "sugar_cane",
        "nether_wart",
        "cocoa",
        "wheat",
        "carrots",
        "potatoes",
        "beetroots",
        "melon_stem",
        "pumpkin_stem",
        "torchflower_crop",
        "pitcher_crop",
        "sweet_berry_bush",
        "cave_vines",
        "wall_sign",
        "player_head",
        "piston_head",
    ];
    const ENDS: [&str; 7] = [
        "_door", "_bed", "_sign", "_banner", "_skull", "_head", "_crop",
    ];
    let name = block.split_once(':').map_or(block, |(_, name)| name);
    !OWN_ITEM.contains(&name) && !ENDS.iter().any(|end| name.ends_with(end))
}

pub fn joins_clicked(face: [i32; 3], half: &str) -> bool {
    (face == [0, 1, 0] && half == "bottom") || (face == [0, -1, 0] && half == "top")
}

pub fn joins_beside(half: &str) -> bool {
    half == "bottom" || half == "top"
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clicked {
    Snow,
    Replaceable,
    Other,
}

pub fn cell(pos: [i32; 3], face: [i32; 3], clicked: Clicked) -> ([i32; 3], [i32; 3]) {
    match clicked {
        Clicked::Snow => (pos, [0, 1, 0]),
        Clicked::Replaceable => (pos, face),
        Clicked::Other => (std::array::from_fn(|i| pos[i] + face[i]), face),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deep(nulls: usize, filled: bool) -> usize {
        depth((nulls, filled), |&(left, filled)| match left {
            0 => None,
            1 if !filled => Some(None),
            _ => Some(Some((left - 1, filled))),
        })
    }

    #[test]
    fn each_null_is_a_step_deeper() {
        assert_eq!([deep(0, true), deep(1, false), deep(1, true)], [1, 2, 2]);
        assert_eq!([deep(5, false), deep(5, true)], [6, 6]);
        assert_eq!(deep(9999, true), 512);
    }

    #[test]
    fn six_fit_into_each_other() {
        assert!(fits(deep(5, true)) && !fits(deep(6, false)));
        assert!(!overflows(deep(4, true)) && overflows(deep(5, false)));
    }

    #[test]
    fn what_had_an_item_of_its_own_is_not_placed() {
        for block in [
            "minecraft:oak_door",
            "minecraft:red_bed",
            "minecraft:redstone_wire",
            "minecraft:tripwire",
            "minecraft:wheat",
            "minecraft:oak_wall_sign",
            "minecraft:oak_hanging_sign",
            "minecraft:zombie_head",
            "minecraft:cake",
            "minecraft:white_banner",
            "othermod:marble_door",
        ] {
            assert!(!is_placed(block), "{block}");
        }
        for block in [
            "minecraft:stone",
            "minecraft:oak_trapdoor",
            "minecraft:torch",
            "minecraft:bedrock",
            "minecraft:tripwire_hook",
            "minecraft:lily_pad",
            "minecraft:oak_slab",
            "openblocks:trophy",
        ] {
            assert!(is_placed(block), "{block}");
        }
    }

    #[test]
    fn equal_slabs_join_where_the_first_is_open() {
        let (up, down, east) = ([0, 1, 0], [0, -1, 0], [1, 0, 0]);
        assert!(joins_clicked(up, "bottom") && joins_clicked(down, "top"));
        assert!(!joins_clicked(up, "top") && !joins_clicked(down, "bottom"));
        assert!(!joins_clicked(east, "bottom"));
        assert!(joins_beside("top") && !joins_beside("double"));
    }

    #[test]
    fn the_block_goes_beside_or_into_what_was_clicked() {
        let east = [1, 0, 0];
        let up = [0, 1, 0];
        assert_eq!(cell([5, 6, 7], east, Clicked::Snow), ([5, 6, 7], up));
        assert_eq!(
            cell([5, 6, 7], east, Clicked::Replaceable),
            ([5, 6, 7], east)
        );
        assert_eq!(cell([5, 6, 7], east, Clicked::Other), ([6, 6, 7], east));
    }
}
