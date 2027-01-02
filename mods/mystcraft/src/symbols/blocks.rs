use crate::age::spec::{BlockKind, BlockRef};
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn push(b: &mut AgeBuilder, id: &str, factor: i32, uses: &[BlockKind]) {
    let mut block = BlockRef::new(id, 0, uses);
    block.factor = factor;
    b.push_block(block);
}

macro_rules! block_pushes {
    ($($fn:ident => $id:literal, $factor:literal, [$($kind:ident),*];)*) => {
        $(fn $fn(b: &mut AgeBuilder) {
            push(b, $id, $factor, &[$(BlockKind::$kind),*]);
        })*
    };
}

block_pushes! {
    stone => "minecraft:stone", 0, [Terrain, Structure, Solid];
    netherrack => "minecraft:netherrack", 0, [Terrain, Structure, Solid];
    end_stone => "minecraft:end_stone", 0, [Terrain, Structure, Solid];
    oak_planks => "minecraft:oak_planks", 0, [Structure, Solid];
    spruce_planks => "minecraft:spruce_planks", 0, [Structure, Solid];
    birch_planks => "minecraft:birch_planks", 0, [Structure, Solid];
    jungle_planks => "minecraft:jungle_planks", 0, [Structure, Solid];
    cobblestone => "minecraft:cobblestone", 0, [Structure, Solid];
    ice => "minecraft:ice", 0, [Structure, Sea, Solid];
    bricks => "minecraft:bricks", 0, [Structure, Solid];
    obsidian => "minecraft:obsidian", 100, [Structure, Solid];
    iron_block => "minecraft:iron_block", 80, [Structure, Solid];
    gold_block => "minecraft:gold_block", 50, [Structure, Solid];
    bookshelf => "minecraft:bookshelf", 10, [Structure, Solid];
    water => "minecraft:water", 0, [Sea, Fluid];
    lava => "minecraft:lava", 0, [Sea, Fluid];
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "block_stone",
        rarity: 0.62,
        words: ["Transform", "Constraint", "Terrain", "Stone"],
        instability: 0,
        apply: stone,
    },
    Symbol {
        id: "block_netherrack",
        rarity: 0.18,
        words: ["Transform", "Constraint", "Terrain", "Netherrack"],
        instability: 0,
        apply: netherrack,
    },
    Symbol {
        id: "block_end_stone",
        rarity: 0.32,
        words: ["Transform", "Constraint", "Terrain", "End Stone"],
        instability: 0,
        apply: end_stone,
    },
    Symbol {
        id: "block_oak_planks",
        rarity: 0.62,
        words: ["Transform", "Constraint", "Static", "Oak Planks"],
        instability: 0,
        apply: oak_planks,
    },
    Symbol {
        id: "block_spruce_planks",
        rarity: 0.62,
        words: ["Transform", "Constraint", "Static", "Spruce Planks"],
        instability: 0,
        apply: spruce_planks,
    },
    Symbol {
        id: "block_birch_planks",
        rarity: 0.62,
        words: ["Transform", "Constraint", "Static", "Birch Planks"],
        instability: 0,
        apply: birch_planks,
    },
    Symbol {
        id: "block_jungle_planks",
        rarity: 0.62,
        words: ["Transform", "Constraint", "Static", "Jungle Planks"],
        instability: 0,
        apply: jungle_planks,
    },
    Symbol {
        id: "block_cobblestone",
        rarity: 0.32,
        words: ["Transform", "Constraint", "Static", "Cobblestone"],
        instability: 0,
        apply: cobblestone,
    },
    Symbol {
        id: "block_ice",
        rarity: 0.42,
        words: ["Transform", "Constraint", "Static", "Ice"],
        instability: 0,
        apply: ice,
    },
    Symbol {
        id: "block_bricks",
        rarity: 0.42,
        words: ["Transform", "Constraint", "Static", "Bricks"],
        instability: 0,
        apply: bricks,
    },
    Symbol {
        id: "block_obsidian",
        rarity: 0.01,
        words: ["Transform", "Constraint", "Machine", "Obsidian"],
        instability: 0,
        apply: obsidian,
    },
    Symbol {
        id: "block_iron_block",
        rarity: 0.1,
        words: ["Transform", "Constraint", "Machine", "Iron Block"],
        instability: 0,
        apply: iron_block,
    },
    Symbol {
        id: "block_gold_block",
        rarity: 0.15,
        words: ["Transform", "Constraint", "Machine", "Gold Block"],
        instability: 0,
        apply: gold_block,
    },
    Symbol {
        id: "block_bookshelf",
        rarity: 0.25,
        words: ["Transform", "Constraint", "Machine", "Bookshelf"],
        instability: 0,
        apply: bookshelf,
    },
    Symbol {
        id: "block_water",
        rarity: 0.62,
        words: ["Transform", "Constraint", "Flow", "Water"],
        instability: 0,
        apply: water,
    },
    Symbol {
        id: "block_lava",
        rarity: 0.28,
        words: ["Transform", "Constraint", "Flow", "Lava"],
        instability: 0,
        apply: lava,
    },
];
