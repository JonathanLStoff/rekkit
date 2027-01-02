use crate::age::spec::{BlockKind, Feature};
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn skylands(b: &mut AgeBuilder) {
    b.spec.sky.cloud_height = 42.5;
    b.spec.sky.horizon = 0.0;
    b.spec.features.push(Feature::Skylands);
}

fn tendrils(b: &mut AgeBuilder) {
    b.add_instability_by_count("tendrils", |k| if k > 10 { 100 } else { 0 });
    let filler = b.take_block(BlockKind::Structure);
    if let Some(block) = &filler {
        b.add_instability(10 * block.factor);
    }
    b.spec.features.push(Feature::Tendrils { filler });
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "skylands",
        rarity: 1.0,
        words: ["Terrain", "Transform", "Void", "Elevate"],
        instability: 0,
        apply: skylands,
    },
    Symbol {
        id: "tendrils",
        rarity: 1.0,
        words: ["Terrain", "Transform", "Growth", "Flow"],
        instability: 0,
        apply: tendrils,
    },
];
