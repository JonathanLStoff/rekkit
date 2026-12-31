//! What a magnet lifts (`MagnetWhitelists`).
//!
//! The original asks which way a block is drawn: everything with the ordinary one (render type 0)
//! goes along, that is every plain cube and a good many blocks that are none. Today's game has no
//! such number, so those are listed here.

/// Kinds of block entity the original lists, and the blocks added since that are such ones in
/// today's game. Its command block is refused by its hardness.
const CONTAINERS: [&str; 14] = [
    "beacon",
    "brewing_stand",
    "chest",
    "trapped_chest",
    "dispenser",
    "dropper",
    "enchanting_table",
    "ender_chest",
    "furnace",
    "blast_furnace",
    "smoker",
    "hopper",
    "note_block",
    "jukebox",
];
/// Copper chests, of every age and waxed or not.
const COPPER_CHEST: &str = "copper_chest";

/// Tags of blocks that go along though they are no full cubes: those the original asks for by
/// their class, and those it draws like a cube.
pub const LIFTED: [&str; 11] = [
    "minecraft:leaves",
    "minecraft:sand",
    "minecraft:stairs",
    "minecraft:fences",
    "minecraft:fence_gates",
    "minecraft:slabs",
    "minecraft:wool_carpets",
    "minecraft:trapdoors",
    "minecraft:pressure_plates",
    "minecraft:buttons",
    "minecraft:candle_cakes",
];
const LIFTED_SINGLE: [&str; 12] = [
    "minecraft:gravel",
    "minecraft:cactus",
    "minecraft:snow",
    "minecraft:farmland",
    "minecraft:dirt_path",
    "minecraft:soul_sand",
    "minecraft:mud",
    "minecraft:honey_block",
    "minecraft:cake",
    "minecraft:moss_carpet",
    "minecraft:pale_moss_carpet",
    // A trapdoor, and the only block of the mod itself that is drawn the ordinary way.
    "openblocks:ladder",
];

/// Tags of blocks that stay though they are full cubes: they have a way of their own to be drawn.
pub const LEFT: [&str; 1] = ["minecraft:logs"];
const LEFT_SINGLE: [&str; 6] = [
    "minecraft:hay_block",
    "minecraft:quartz_block",
    "minecraft:chiseled_quartz_block",
    "minecraft:quartz_pillar",
    "minecraft:piston",
    "minecraft:sticky_piston",
];
/// The mod draws its own blocks itself.
const OWN: &str = "openblocks:";

const CUBE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

/// A block as the magnet sees it.
#[derive(Clone, Copy, Debug)]
pub struct Block<'a> {
    pub id: &'a str,
    pub is_air: bool,
    pub hardness: f32,
    /// What one runs into, in the block's own cell.
    pub collision: &'a [[f64; 6]],
    /// It is in one of `LIFTED`.
    pub is_lifted: bool,
    /// It is in one of `LEFT`.
    pub is_left: bool,
    pub has_block_entity: bool,
}

pub fn lifts_block(block: &Block) -> bool {
    if block.is_air || block.hardness < 0.0 {
        return false;
    }
    if block.has_block_entity {
        return is_container(block.id);
    }
    if LIFTED_SINGLE.contains(&block.id) {
        return true;
    }
    if block.is_left || LEFT_SINGLE.contains(&block.id) || block.id.starts_with(OWN) {
        return false;
    }
    block.is_lifted || block.collision == [CUBE]
}

fn is_container(id: &str) -> bool {
    let name = id.strip_prefix("minecraft:");
    name.is_some_and(|name| CONTAINERS.contains(&name) || name.ends_with(COPPER_CHEST))
}

/// Everything alive, and items, boats and carts.
pub fn lifts_entity(kind: &str, is_living: bool) -> bool {
    let name = kind.split_once(':').map_or(kind, |(_, name)| name);
    is_living
        || kind == "minecraft:item"
        || name == "minecart"
        || ["_minecart", "_boat", "_raft"]
            .iter()
            .any(|end| name.ends_with(end))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLAB: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 0.5, 1.0];
    const POST: [f64; 6] = [0.375, 0.0, 0.375, 0.625, 1.5, 0.625];

    fn block<'a>(id: &'a str, collision: &'a [[f64; 6]]) -> Block<'a> {
        Block {
            id,
            is_air: false,
            hardness: 1.0,
            collision,
            is_lifted: false,
            is_left: false,
            has_block_entity: false,
        }
    }

    #[test]
    fn full_cubes_go_along_but_for_those_drawn_in_their_own_way() {
        for id in [
            "stone",
            "iron_ore",
            "glass",
            "ice",
            "note_block",
            "basalt",
            "bone_block",
            "smooth_quartz",
        ] {
            let id = format!("minecraft:{id}");
            assert!(lifts_block(&block(&id, &[CUBE])), "{id}");
        }
        for id in [
            "minecraft:hay_block",
            "minecraft:quartz_block",
            "minecraft:chiseled_quartz_block",
            "minecraft:quartz_pillar",
            "minecraft:piston",
            "minecraft:sticky_piston",
            "openblocks:sponge",
            "openblocks:elevator",
        ] {
            assert!(!lifts_block(&block(id, &[CUBE])), "{id}");
        }
        let log = Block {
            is_left: true,
            ..block("other:birch_log", &[CUBE])
        };
        assert!(!lifts_block(&log));
    }

    #[test]
    fn what_is_no_cube_goes_along_by_its_tag_or_its_name() {
        for shape in [&[SLAB][..], &[POST], &[]] {
            let tagged = Block {
                is_lifted: true,
                ..block("other:thing", shape)
            };
            assert!(lifts_block(&tagged));
            assert!(!lifts_block(&block("other:thing", shape)));
        }
        for id in ["cactus", "snow", "farmland", "soul_sand", "cake"] {
            let id = format!("minecraft:{id}");
            assert!(lifts_block(&block(&id, &[SLAB])), "{id}");
        }
        assert!(lifts_block(&block("openblocks:ladder", &[SLAB])));
        for id in ["oak_door", "red_bed", "torch", "rail", "anvil", "cauldron"] {
            let id = format!("minecraft:{id}");
            assert!(!lifts_block(&block(&id, &[SLAB])), "{id}");
        }
    }

    #[test]
    fn of_those_that_hold_something_only_the_listed_ones() {
        fn holds(id: &str) -> bool {
            lifts_block(&Block {
                has_block_entity: true,
                ..block(id, &[CUBE])
            })
        }
        for id in ["chest", "furnace", "jukebox", "waxed_oxidized_copper_chest"] {
            assert!(holds(&format!("minecraft:{id}")), "{id}");
        }
        for id in ["spawner", "shulker_box", "barrel"] {
            assert!(!holds(&format!("minecraft:{id}")), "{id}");
        }
        assert!(!holds("openblocks:tank") && !holds("other:chest"));
    }

    #[test]
    fn neither_air_nor_what_cannot_be_broken() {
        let air = Block {
            is_air: true,
            ..block("minecraft:air", &[])
        };
        assert!(!lifts_block(&air));
        for has_block_entity in [false, true] {
            let hard = Block {
                hardness: -1.0,
                is_lifted: true,
                has_block_entity,
                ..block("minecraft:chest", &[CUBE])
            };
            assert!(!lifts_block(&hard));
        }
    }

    #[test]
    fn each_kind_of_entity() {
        let things = [
            "minecraft:item",
            "minecraft:minecart",
            "minecraft:chest_minecart",
            "minecraft:oak_boat",
            "minecraft:bamboo_chest_raft",
        ];
        assert!(things.iter().all(|kind| lifts_entity(kind, false)));
        assert!(lifts_entity("minecraft:cow", true) && lifts_entity("minecraft:player", true));
        let not = [
            "minecraft:arrow",
            "minecraft:painting",
            "minecraft:experience_orb",
            "openblocks:player_magnet",
            "openblocks:mounted_block",
            "openblocks:hang_glider",
        ];
        assert!(!not.iter().any(|kind| lifts_entity(kind, false)));
    }
}
