use crate::age::spec::Feature;
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn add(b: &mut AgeBuilder, feature: Feature) {
    b.spec.features.push(feature);
}

fn caves(b: &mut AgeBuilder) {
    add(b, Feature::Caves);
}

fn ravines(b: &mut AgeBuilder) {
    add(b, Feature::Ravines);
}

fn dense_ores(b: &mut AgeBuilder) {
    add(b, Feature::DenseOres);
}

fn star_fissure(b: &mut AgeBuilder) {
    add(b, Feature::StarFissure);
}

fn crystals(b: &mut AgeBuilder) {
    b.add_instability_by_count("cry_form_cry", |k| if k > 3 { 200 } else { 0 });
    add(b, Feature::Crystals { glowstone: false });
}

fn glowstone_crystals(b: &mut AgeBuilder) {
    b.add_instability_by_count("cry_form_glow", |k| if k > 3 { 200 } else { 0 });
    add(b, Feature::Crystals { glowstone: true });
}

fn dungeons(b: &mut AgeBuilder) {
    b.add_instability_by_count("dungeons", |k| if k > 3 { 100 } else { 0 });
    add(b, Feature::Dungeons);
}

fn huge_trees(b: &mut AgeBuilder) {
    add(b, Feature::HugeTrees);
}

fn villages(b: &mut AgeBuilder) {
    b.add_instability_by_count("villages", |k| if k > 3 { 100 } else { 0 });
    add(b, Feature::Villages);
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "caves",
        rarity: 1.0,
        words: ["Terrain", "Transform", "Void", "Flow"],
        instability: 0,
        apply: caves,
    },
    Symbol {
        id: "ravines",
        rarity: 1.0,
        words: ["Terrain", "Transform", "Void", "Weave"],
        instability: 0,
        apply: ravines,
    },
    Symbol {
        id: "dense_ores",
        rarity: 0.31,
        words: ["Survival", "Stimulate", "Machine", "Chaos"],
        instability: 600,
        apply: dense_ores,
    },
    Symbol {
        id: "star_fissure",
        rarity: 1.0,
        words: ["Nature", "Harmony", "Mutual", "Void"],
        instability: 0,
        apply: star_fissure,
    },
    Symbol {
        id: "cry_form_cry",
        rarity: 1.0,
        words: ["Nature", "Encourage", "Growth", "Machine"],
        instability: 0,
        apply: crystals,
    },
    Symbol {
        id: "cry_form_glow",
        rarity: 1.0,
        words: ["Nature", "Encourage", "Growth", "Energy"],
        instability: 0,
        apply: glowstone_crystals,
    },
    Symbol {
        id: "huge_trees",
        rarity: 1.0,
        words: ["Nature", "Stimulate", "Spur", "Elevate"],
        instability: 0,
        apply: huge_trees,
    },
    Symbol {
        id: "villages",
        rarity: 1.0,
        words: ["Civilization", "Society", "Harmony", "Nurture"],
        instability: 0,
        apply: villages,
    },
    Symbol {
        id: "dungeons",
        rarity: 1.0,
        words: ["Civilization", "Constraint", "Chain", "Resurrect"],
        instability: 0,
        apply: dungeons,
    },
];
