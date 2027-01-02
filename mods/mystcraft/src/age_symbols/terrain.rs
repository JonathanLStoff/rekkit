use crate::age::spec::{BlockKind, BlockRef, Terrain};
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn ground(b: &mut AgeBuilder, terrain: Terrain) {
    b.spec.terrain = terrain;
    if let Some(block) = b.take_block(BlockKind::Terrain) {
        b.add_instability(100 * block.factor);
        b.spec.fill_block = Some(block);
    }
    if let Some(block) = b.take_block(BlockKind::Sea) {
        b.add_instability(100 * block.factor);
        b.spec.sea_block = Some(block);
    }
}

fn normal(b: &mut AgeBuilder) {
    ground(b, Terrain::Normal);
}

fn flat(b: &mut AgeBuilder) {
    ground(b, Terrain::Flat);
}

fn nether(b: &mut AgeBuilder) {
    ground(b, Terrain::Nether);
    b.spec.sky.cloud_height = 200.0;
    b.spec.sky.horizon = 128.0;
    b.spec.sea = 32;
}

fn end(b: &mut AgeBuilder) {
    ground(b, Terrain::End);
    if b.spec.sea_block.is_none() {
        b.spec.sea_block = Some(BlockRef::new("minecraft:air", 0, &[BlockKind::Sea]));
    }
    b.spec.sky.horizon = 0.0;
    b.spec.sea = 49;
}

fn void(b: &mut AgeBuilder) {
    b.spec.terrain = Terrain::Void;
    b.spec.sky.cloud_height = 0.0;
    b.spec.sky.horizon = 0.0;
    b.spec.sky.hide_horizon = true;
    b.spec.sky.hide_void = true;
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "terrain_gen_normal",
        rarity: 0.93,
        words: ["Terrain", "Form", "Tradition", "Flow"],
        instability: 0,
        apply: normal,
    },
    Symbol {
        id: "terrain_gen_flat",
        rarity: 0.64,
        words: ["Terrain", "Form", "Inhibit", "Motion"],
        instability: 0,
        apply: flat,
    },
    Symbol {
        id: "terrain_gen_nether",
        rarity: 0.56,
        words: ["Terrain", "Form", "Constraint", "Entropy"],
        instability: 0,
        apply: nether,
    },
    Symbol {
        id: "terrain_gen_end",
        rarity: 0.73,
        words: ["Terrain", "Form", "Ethereal", "Flow"],
        instability: 0,
        apply: end,
    },
    Symbol {
        id: "terrain_gen_void",
        rarity: 0.73,
        words: ["Terrain", "Form", "Infinite", "Void"],
        instability: 0,
        apply: void,
    },
];
