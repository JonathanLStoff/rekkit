//! The tables of `TreeDefinition`: every species and the crosses that give it.

use super::slot::{
    FERTILITY, FIREPROOF, FRUITS, GIRTH, GROWTH, HEIGHT, MATURATION, PLANT, SAPPINESS, YIELD,
};
use super::{Family, Foliage, Mutation, Species};
use crate::genetics::climate::{Humidity, Temperature};

/// A dominant deciduous tree that bears no family's fruit and is as plain as its genus.
const fn t(
    uid: &'static str,
    name: &'static str,
    binomial: &'static str,
    branch: &'static str,
    [colour, mated]: [u32; 2],
    [log, fireproof_log]: [&'static str; 2],
) -> Species {
    Species {
        uid,
        name,
        binomial,
        branch,
        dominant: true,
        foliage: Foliage::Deciduous,
        colour,
        mated,
        log,
        fireproof_log,
        families: &[],
        genes: &[],
    }
}

macro_rules! wood {
    ($name:literal) => {
        [
            concat!("forestry:", $name, "_log"),
            concat!("forestry:", $name, "_log_fireproof"),
        ]
    };
}

/// A vanilla log has no fireproof twin.
const fn vanilla(log: &'static str) -> [&'static str; 2] {
    [log, log]
}

const POMES: &[Family] = &[Family::Pomes];
const STONE: &[Family] = &[Family::Prunes, Family::Pomes];
const ORCHARD: &[Family] = &[Family::Nux, Family::Prunes, Family::Pomes];
const JUNGLE: &[Family] = &[Family::Jungle];
const JUNGLE_NUX: &[Family] = &[Family::Jungle, Family::Nux];
const JUNGLE_PRUNES: &[Family] = &[Family::Jungle, Family::Prunes];

/// Oak first, then in `TreeDefinition`'s order.
#[rustfmt::skip]
pub static SPECIES: &[Species] = &[
    Species {
        dominant: false,
        families: POMES,
        genes: &[(FRUITS, "fruitApple"), (FERTILITY, "saplingsAverage"), (MATURATION, "maturationFaster")],
        ..t("treeOak", "Apple Oak", "robur", "Quercus", [4764952, 6749986], vanilla("minecraft:oak_log"))
    },
    Species {
        dominant: false,
        families: POMES,
        genes: &[(FERTILITY, "saplingsAverage"), (MATURATION, "maturationFaster"), (GIRTH, "i2d")],
        ..t("treeDarkOak", "Dark Oak", "velutina", "Quercus", [4764952, 6749986], vanilla("minecraft:dark_oak_log"))
    },
    Species {
        dominant: false,
        genes: &[(FERTILITY, "saplingsAverage"), (MATURATION, "maturationFaster")],
        ..t("treeBirch", "Silver Birch", "pendula", "Betula", [8431445, 11585096], vanilla("minecraft:birch_log"))
    },
    Species {
        families: ORCHARD,
        genes: &[(FERTILITY, "saplingsLow"), (SAPPINESS, "sappinessLower"), (YIELD, "yieldLower")],
        ..t("treeLime", "Silver Lime", "pendula", "Tilia", [6201607, 8840714], wood!("lime"))
    },
    Species {
        families: ORCHARD,
        genes: &[(FRUITS, "fruitWalnut"), (FERTILITY, "saplingsLower"), (YIELD, "yieldAverage"), (SAPPINESS, "sappinessLower"), (HEIGHT, "heightAverage"), (GIRTH, "i2d")],
        ..t("treeWalnut", "Common Walnut", "regia", "Juglans", [7965781, 11585096], wood!("walnut"))
    },
    Species {
        families: ORCHARD,
        genes: &[(FRUITS, "fruitChestnut"), (YIELD, "yieldAverage"), (SAPPINESS, "sappinessLower"), (HEIGHT, "heightLarge"), (GIRTH, "i2d")],
        ..t("treeChestnut", "Sweet Chestnut", "sativa", "Castanea", [6201607, 11585096], wood!("chestnut"))
    },
    Species {
        families: STONE,
        genes: &[(FRUITS, "fruitCherry"), (FERTILITY, "saplingsLow"), (YIELD, "yieldAverage"), (SAPPINESS, "sappinessLow"), (HEIGHT, "heightSmaller")],
        ..t("treeCherry", "Hill Cherry", "serrulata", "Prunus", [15110618, 15089241], wood!("cherry"))
    },
    Species {
        families: STONE,
        genes: &[(FRUITS, "fruitLemon"), (YIELD, "yieldLower"), (SAPPINESS, "sappinessAverage"), (HEIGHT, "heightSmallest")],
        ..t("treeLemon", "Lemon", "limon", "Citrus", [8957780, 10729552], wood!("citrus"))
    },
    Species {
        families: STONE,
        genes: &[(FRUITS, "fruitPlum"), (YIELD, "yieldHigh"), (SAPPINESS, "sappinessAverage"), (HEIGHT, "heightSmallest")],
        ..t("treePlum", "Plum", "domestica", "Prunus", [5804614, 10729552], wood!("plum"))
    },
    Species {
        foliage: Foliage::Maple,
        families: STONE,
        genes: &[(FERTILITY, "saplingsLow"), (SAPPINESS, "sappinessLower"), (HEIGHT, "heightAverage")],
        ..t("treeMaple", "Sugar Maple", "saccharum", "Acer", [13956133, 6396476], wood!("maple"))
    },
    Species {
        dominant: false,
        foliage: Foliage::Conifers,
        genes: &[(FERTILITY, "saplingsAverage"), (HEIGHT, "heightAverage"), (MATURATION, "maturationFaster")],
        ..t("treeSpruce", "Red Spruce", "abies", "Picea", [6396257, 5479698], vanilla("minecraft:spruce_log"))
    },
    Species {
        foliage: Foliage::Conifers,
        genes: &[(FERTILITY, "saplingsLow"), (SAPPINESS, "sappinessLower"), (HEIGHT, "heightAverage")],
        ..t("treeLarch", "Mundane Larch", "decidua", "Larix", [6918032, 5675158], wood!("larch"))
    },
    Species {
        foliage: Foliage::Conifers,
        genes: &[(FERTILITY, "saplingsLow"), (SAPPINESS, "sappinessLower"), (HEIGHT, "heightAverage")],
        ..t("treePine", "Bull Pine", "sabiniana", "Pinus", [16711567, 16767375], wood!("pine"))
    },
    Species {
        dominant: false,
        foliage: Foliage::Conifers,
        genes: &[(HEIGHT, "heightLargest"), (SAPPINESS, "sappinessLower"), (MATURATION, "maturationSlower"), (GIRTH, "i3d"), (FIREPROOF, "boolTrue")],
        ..t("treeSequioa", "Coast Sequoia", "sempervirens", "Sequoia", [4296305, 5675158], wood!("sequoia"))
    },
    Species {
        dominant: false,
        foliage: Foliage::Conifers,
        genes: &[(HEIGHT, "heightGigantic"), (SAPPINESS, "sappinessLowest"), (MATURATION, "maturationSlowest"), (GIRTH, "i4d"), (FIREPROOF, "boolTrue")],
        ..t("treeGigant", "Giant Sequoia", "giganteum", "Sequoiadendron", [7570484, 10796106], wood!("giganteum"))
    },
    Species {
        dominant: false,
        foliage: Foliage::Jungle,
        families: JUNGLE,
        genes: &[(FRUITS, "fruitCocoa"), (HEIGHT, "heightLarger"), (MATURATION, "maturationFast")],
        ..t("treeJungle", "Jungle", "tectona", "", [4764952, 6654231], vanilla("minecraft:jungle_log"))
    },
    Species {
        foliage: Foliage::Jungle,
        families: JUNGLE,
        genes: &[(SAPPINESS, "sappinessLower")],
        ..t("treeTeak", "Teak", "grandis", "Tectona", [16711567, 16767375], wood!("teak"))
    },
    Species {
        foliage: Foliage::Jungle,
        families: JUNGLE,
        genes: &[(SAPPINESS, "sappinessLower"), (HEIGHT, "heightLarge"), (GIRTH, "i2d")],
        ..t("treeIpe", "Ipe", "serratifolia", "Tabebuia", [16634375, 11374340], wood!("ipe"))
    },
    Species {
        foliage: Foliage::Jungle,
        families: JUNGLE_PRUNES,
        genes: &[(HEIGHT, "heightLarge"), (SAPPINESS, "sappinessLow"), (MATURATION, "maturationSlow")],
        ..t("treeKapok", "Kapok", "pentandra", "Ceiba", [9017467, 9022110], wood!("kapok"))
    },
    Species {
        foliage: Foliage::Jungle,
        families: JUNGLE_PRUNES,
        genes: &[(HEIGHT, "heightAverage"), (SAPPINESS, "sappinessLow"), (MATURATION, "maturationSlower"), (GIRTH, "i3d")],
        ..t("treeEbony", "Myrtle Ebony", "pentamera", "Diospyros", [10670666, 12898890], wood!("ebony"))
    },
    Species {
        dominant: false,
        foliage: Foliage::Jungle,
        families: &[Family::Nux],
        genes: &[(HEIGHT, "heightLarge"), (GIRTH, "i2d")],
        ..t("treeZebrawood", "Zebrawood", "graveolens", "Astronium", [10670666, 12898890], wood!("zebrawood"))
    },
    Species {
        foliage: Foliage::Jungle,
        families: JUNGLE,
        genes: &[(HEIGHT, "heightLarge"), (SAPPINESS, "sappinessLow"), (MATURATION, "maturationSlow"), (GIRTH, "i2d")],
        ..t("treeMahogony", "Yellow Meranti", "gibbosa", "Shorea", [9089364, 11120980], wood!("mahogany"))
    },
    Species {
        families: JUNGLE_NUX,
        ..t("treeAcaciaVanilla", "Acacia", "aneura", "Acacia", [6381825, 11776770], vanilla("minecraft:acacia_log"))
    },
    Species {
        families: JUNGLE_NUX,
        genes: &[(PLANT, "plantTypeDesert")],
        ..t("treeAcacia", "Desert Acacia", "erioloba", "Acacia", [7638044, 11776770], wood!("acacia"))
    },
    Species {
        families: JUNGLE,
        genes: &[(SAPPINESS, "sappinessLower"), (HEIGHT, "heightLarge")],
        ..t("treePadauk", "Padauk", "soyauxii", "Pterocarpus", [13688716, 4414514], wood!("padauk"))
    },
    Species {
        families: JUNGLE_NUX,
        genes: &[(FERTILITY, "saplingsHigh"), (SAPPINESS, "sappinessLower"), (HEIGHT, "heightLarge")],
        ..t("treeBalsa", "Balsa", "pyramidale", "Ochroma", [5876736, 16711567], wood!("balsa"))
    },
    Species {
        dominant: false,
        families: JUNGLE,
        genes: &[(HEIGHT, "heightLargest")],
        ..t("treeCocobolo", "Cocobolo", "retusa", "Dalbergia", [6988154, 4750668], wood!("cocobolo"))
    },
    Species {
        families: JUNGLE_NUX,
        genes: &[(FERTILITY, "saplingsLowest"), (GIRTH, "i2d")],
        ..t("treeWenge", "Wenge", "laurentii", "Millettia", [11379031, 11373143], wood!("wenge"))
    },
    Species {
        families: JUNGLE_NUX,
        genes: &[(HEIGHT, "heightLarge"), (PLANT, "plantTypeDesert"), (SAPPINESS, "sappinessLower"), (MATURATION, "maturationSlow"), (GIRTH, "i3d")],
        ..t("treeBaobab", "Grandidier's Baobab", "digitata", "Adansonia", [16711567, 16767375], wood!("baobab"))
    },
    Species {
        families: &[Family::Jungle, Family::Pomes, Family::Prunes],
        genes: &[(HEIGHT, "heightSmall"), (SAPPINESS, "sappinessHigh"), (MATURATION, "maturationSlowest")],
        ..t("treeMahoe", "Blue Mahoe", "elatum", "Talipariti", [10533403, 7971189], wood!("mahoe"))
    },
    Species {
        foliage: Foliage::Willow,
        families: ORCHARD,
        genes: &[(HEIGHT, "heightAverage"), (SAPPINESS, "sappinessLow"), (MATURATION, "maturationFaster")],
        ..t("treeWillow", "White Willow", "alba", "Salix", [10729637, 10729552], wood!("willow"))
    },
    Species {
        families: JUNGLE,
        genes: &[(GROWTH, "growthTropical"), (HEIGHT, "heightLarge"), (SAPPINESS, "sappinessLow"), (MATURATION, "maturationSlow")],
        ..t("treeSipiri", "Sipiri", "rodiei", "Chlorocardium", [6785297, 7971189], wood!("greenheart"))
    },
    Species {
        foliage: Foliage::Palm,
        families: JUNGLE_NUX,
        genes: &[(FRUITS, "fruitPapaya"), (FERTILITY, "saplingsLow"), (SAPPINESS, "sappinessLower"), (HEIGHT, "heightAverage")],
        ..t("treePapaya", "Papaya", "papaya", "Carica", [7184216, 7726709], wood!("papaya"))
    },
    Species {
        foliage: Foliage::Palm,
        families: JUNGLE_NUX,
        genes: &[(FRUITS, "fruitDates"), (FERTILITY, "saplingsLow"), (YIELD, "yieldLow"), (SAPPINESS, "sappinessLow"), (HEIGHT, "heightAverage")],
        ..t("treeDate", "Date Palm", "dactylifera", "Phoenix", [13356409, 11793264], wood!("palm"))
    },
    Species {
        families: STONE,
        genes: &[(HEIGHT, "heightSmall"), (SAPPINESS, "sappinessLow"), (MATURATION, "maturationSlower")],
        ..t("treePoplar", "White Poplar", "alba", "Populus", [10729637, 5479698], wood!("poplar"))
    },
];

const fn m(result: &'static str, one: &'static str, two: &'static str, chance: f32) -> Mutation {
    Mutation {
        result,
        parents: [one, two],
        chance,
        heat: None,
        wet: None,
    }
}

/// Willows and greenhearts only cross where it is warm and damp.
const fn swamp(mutation: Mutation) -> Mutation {
    Mutation {
        heat: Some((Temperature::Warm, Temperature::Hot)),
        wet: Some((Humidity::Damp, Humidity::Damp)),
        ..mutation
    }
}

#[rustfmt::skip]
pub static MUTATIONS: &[Mutation] = &[
    m("treeLime", "treeBirch", "treeOak", 15.0),
    m("treeWalnut", "treeLime", "treeCherry", 10.0),
    m("treeChestnut", "treeWalnut", "treeLime", 10.0),
    m("treeChestnut", "treeWalnut", "treeCherry", 10.0),
    m("treeCherry", "treeLime", "treeOak", 10.0),
    m("treeCherry", "treeLime", "treeBirch", 10.0),
    m("treeLemon", "treeLime", "treeCherry", 5.0),
    m("treePlum", "treeLemon", "treeCherry", 5.0),
    m("treeMaple", "treeSpruce", "treeLarch", 5.0),
    m("treeLarch", "treeSpruce", "treeBirch", 10.0),
    m("treeLarch", "treeSpruce", "treeOak", 10.0),
    m("treePine", "treeSpruce", "treeLarch", 10.0),
    m("treeSequioa", "treeLarch", "treePine", 5.0),
    m("treeTeak", "treeDarkOak", "treeJungle", 10.0),
    m("treeIpe", "treeTeak", "treeDarkOak", 10.0),
    m("treeKapok", "treeJungle", "treeTeak", 10.0),
    m("treeEbony", "treeDarkOak", "treeKapok", 10.0),
    m("treeZebrawood", "treeEbony", "treePoplar", 5.0),
    m("treeMahogony", "treeKapok", "treeEbony", 10.0),
    m("treeAcacia", "treeTeak", "treeBalsa", 10.0),
    m("treePadauk", "treeAcaciaVanilla", "treeJungle", 10.0),
    m("treeBalsa", "treeTeak", "treeAcaciaVanilla", 10.0),
    m("treeCocobolo", "treeAcacia", "treeDarkOak", 10.0),
    m("treeWenge", "treeCocobolo", "treeBalsa", 10.0),
    m("treeBaobab", "treeBalsa", "treeWenge", 10.0),
    m("treeMahoe", "treeBalsa", "treeAcacia", 5.0),
    swamp(m("treeWillow", "treeOak", "treeBirch", 10.0)),
    swamp(m("treeWillow", "treeOak", "treeLime", 10.0)),
    swamp(m("treeWillow", "treeLime", "treeBirch", 10.0)),
    swamp(m("treeSipiri", "treeKapok", "treeMahogony", 10.0)),
    m("treePapaya", "treeJungle", "treeCherry", 5.0),
    m("treeDate", "treeJungle", "treePapaya", 5.0),
    m("treePoplar", "treeBirch", "treeWillow", 5.0),
    m("treePoplar", "treeOak", "treeWillow", 5.0),
    m("treePoplar", "treeLime", "treeWillow", 5.0),
];
