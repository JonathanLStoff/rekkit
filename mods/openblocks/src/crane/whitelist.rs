//! What a magnet lifts (`MagnetWhitelists`).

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

/// Tags of blocks that go along though they are no full cubes. The original asks for its classes
/// of sand, stairs, fences and gates.
pub const TAGS: [&str; 5] = [
    "minecraft:leaves",
    "minecraft:sand",
    "minecraft:stairs",
    "minecraft:fences",
    "minecraft:fence_gates",
];
const SINGLE: [&str; 2] = ["minecraft:gravel", "minecraft:cactus"];

const CUBE: [f64; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];

/// A block as the magnet sees it.
#[derive(Clone, Copy, Debug)]
pub struct Block<'a> {
    pub id: &'a str,
    pub is_air: bool,
    pub hardness: f32,
    /// What one runs into, in the block's own cell.
    pub collision: &'a [[f64; 6]],
    /// It is in one of `TAGS`.
    pub is_tagged: bool,
    pub has_block_entity: bool,
}

pub fn lifts_block(block: &Block) -> bool {
    if block.is_air || block.hardness < 0.0 {
        return false;
    }
    if block.has_block_entity {
        return is_container(block.id);
    }
    // An ordinary cube has the render type 0 in the original.
    block.collision == [CUBE] || block.is_tagged || SINGLE.contains(&block.id)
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

    /// id, hardness, collision, tagged, block entity.
    type Row = (
        &'static str,
        f32,
        &'static [[f64; 6]],
        bool,
        bool,
        &'static str,
    );

    #[test]
    fn each_kind_of_block() {
        let yes: [Row; 14] = [
            ("minecraft:stone", 1.5, &[CUBE], false, false, "a cube"),
            ("minecraft:iron_ore", 3.0, &[CUBE], false, false, "an ore"),
            ("minecraft:glass", 0.3, &[CUBE], false, false, "glass"),
            ("minecraft:oak_leaves", 0.2, &[CUBE], true, false, "leaves"),
            ("minecraft:sand", 0.5, &[CUBE], true, false, "sand"),
            ("minecraft:oak_stairs", 2.0, &[SLAB], true, false, "stairs"),
            ("minecraft:oak_fence", 2.0, &[POST], true, false, "a fence"),
            (
                "minecraft:oak_fence_gate",
                2.0,
                &[],
                true,
                false,
                "an open gate",
            ),
            ("minecraft:cactus", 0.4, &[POST], false, false, "a cactus"),
            ("minecraft:chest", 2.5, &[SLAB], false, true, "a chest"),
            ("minecraft:furnace", 3.5, &[CUBE], false, true, "a furnace"),
            ("minecraft:jukebox", 2.0, &[CUBE], false, true, "a jukebox"),
            (
                "minecraft:waxed_oxidized_copper_chest",
                3.0,
                &[SLAB],
                false,
                true,
                "a copper chest",
            ),
            (
                "minecraft:note_block",
                0.8,
                &[CUBE],
                false,
                false,
                "a note block",
            ),
        ];
        let no: [Row; 11] = [
            ("minecraft:bedrock", -1.0, &[CUBE], false, false, "bedrock"),
            (
                "minecraft:command_block",
                -1.0,
                &[CUBE],
                false,
                true,
                "a command block",
            ),
            ("minecraft:spawner", 5.0, &[CUBE], false, true, "a spawner"),
            (
                "minecraft:shulker_box",
                2.0,
                &[CUBE],
                false,
                true,
                "a shulker box",
            ),
            ("minecraft:barrel", 2.5, &[CUBE], false, true, "a barrel"),
            ("openblocks:tank", 1.0, &[CUBE], false, true, "our tank"),
            ("other:chest", 1.0, &[CUBE], false, true, "another's chest"),
            ("minecraft:oak_door", 3.0, &[SLAB], false, false, "a door"),
            ("minecraft:red_bed", 0.2, &[SLAB], false, false, "a bed"),
            (
                "minecraft:piston",
                1.5,
                &[SLAB],
                false,
                false,
                "a piston that is out",
            ),
            ("minecraft:torch", 0.0, &[], false, false, "a torch"),
        ];
        for (rows, lifts) in [(&yes[..], true), (&no[..], false)] {
            for &(id, hardness, collision, is_tagged, has_block_entity, what) in rows {
                let block = Block {
                    id,
                    is_air: false,
                    hardness,
                    collision,
                    is_tagged,
                    has_block_entity,
                };
                assert_eq!(lifts_block(&block), lifts, "{what}");
            }
        }
        let air = Block {
            id: "minecraft:air",
            is_air: true,
            hardness: 0.0,
            collision: &[],
            is_tagged: false,
            has_block_entity: false,
        };
        assert!(!lifts_block(&air));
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
