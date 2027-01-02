use crate::age::spec::Feature;
use crate::age::AgeBuilder;
use crate::symbols::Symbol;

fn add(b: &mut AgeBuilder, feature: Feature) {
    b.spec.features.push(feature);
}

fn lakes(b: &mut AgeBuilder) {
    add(b, Feature::Lakes);
}

fn lava_lakes(b: &mut AgeBuilder) {
    add(b, Feature::LavaLakes);
}

fn obelisks(b: &mut AgeBuilder) {
    b.add_instability_by_count("obelisks", |k| if k > 8 { 100 } else { 0 });
    add(b, Feature::Obelisks);
}

fn mineshafts(b: &mut AgeBuilder) {
    b.add_instability_by_count("mineshafts", |k| if k > 3 { 100 } else { 0 });
    add(b, Feature::Mineshafts);
}

fn strongholds(b: &mut AgeBuilder) {
    b.add_instability_by_count("strongholds", |k| if k > 3 { 100 } else { 0 });
    add(b, Feature::Strongholds);
}

fn nether_fort(b: &mut AgeBuilder) {
    b.add_instability_by_count("nether_fort", |k| if k > 3 { 100 } else { 0 });
    add(b, Feature::NetherFortress);
}

pub const SYMBOLS: &[Symbol] = &[
    Symbol {
        id: "lakes",
        rarity: 1.0,
        words: ["Nature", "Flow", "Static", "Nurture"],
        instability: 0,
        apply: lakes,
    },
    Symbol {
        id: "lava_lakes",
        rarity: 1.0,
        words: ["Nature", "Flow", "Static", "Energy"],
        instability: 0,
        apply: lava_lakes,
    },
    Symbol {
        id: "obelisks",
        rarity: 1.0,
        words: ["Civilization", "Resilience", "Static", "Form"],
        instability: 0,
        apply: obelisks,
    },
    Symbol {
        id: "mineshafts",
        rarity: 1.0,
        words: ["Civilization", "Machine", "Motion", "Tradition"],
        instability: 0,
        apply: mineshafts,
    },
    Symbol {
        id: "strongholds",
        rarity: 1.0,
        words: ["Civilization", "Wisdom", "Future", "Honor"],
        instability: 0,
        apply: strongholds,
    },
    Symbol {
        id: "nether_fort",
        rarity: 1.0,
        words: ["Civilization", "Machine", "Power", "Entropy"],
        instability: 0,
        apply: nether_fort,
    },
];
