//! The tables of `ButterflyDefinition` and `MothDefinition`.

use super::Species;
use super::slot::{FERTILITY, HEAT_TOLERANCE, LIFESPAN, METABOLISM, SIZE, SPEED, WET_TOLERANCE};
use crate::genetics::climate::{Humidity, Temperature};

/// A dominant day flyer of the plainest climate.
const fn s(
    uid: &'static str,
    name: &'static str,
    binomial: &'static str,
    branch: &'static str,
    colour: u32,
    rarity: f32,
) -> Species {
    Species {
        uid,
        name,
        binomial,
        branch,
        dominant: true,
        rarity,
        colour,
        flight_distance: 5.0,
        nocturnal: false,
        temperature: Temperature::Normal,
        humidity: Humidity::Normal,
        biomes: &[],
        loot: &[],
        caterpillar_loot: &[],
        genes: &[],
    }
}

const fn moth(species: Species) -> Species {
    Species {
        nocturnal: true,
        ..species
    }
}

const fn tropical(species: Species) -> Species {
    Species {
        temperature: Temperature::Warm,
        humidity: Humidity::Damp,
        ..species
    }
}

/// The default, `mothBrimstone`, first; then the butterflies and the other moths.
#[rustfmt::skip]
pub static SPECIES: &[Species] = &[
    moth(s("mothBrimstone", "Brimstone Moth", "luteolata", "Opisthograptis", 16771648, 1.0)),
    Species { genes: &[(SIZE, "sizeAverage")], ..s("lepiCabbageWhite", "Cabbage White", "rapae", "Pieris", 13434862, 1.0) },
    s("lepiBrimstone", "Brimstone", "rhamni", "Gonepteryx", 15789624, 1.0),
    Species { genes: &[(SIZE, "sizeSmaller")], ..s("lepiAurora", "Orange Tip", "cardamines", "Anthocharis", 14896901, 0.5) },
    Species { genes: &[(SPEED, "speedSlow")], ..s("lepiPostillion", "Common Clouded Yellow", "croceus", "Colias", 14122500, 0.5) },
    Species { genes: &[(SPEED, "speedSlower")], ..s("lepiPalaenoSulphur", "Palaeno Sulphur", "palaeno", "Colias", 16317347, 0.4) },
    Species { genes: &[(SPEED, "speedSlower")], ..s("lepiReseda", "Eastern Bath White", "edusa", "Pontia", 7634248, 0.3) },
    Species {
        genes: &[(SIZE, "sizeSmaller"), (LIFESPAN, "lifespanShort")],
        ..s("lepiSpringAzure", "Holly Blue", "argiolus", "Celastrina", 12110562, 0.3)
    },
    Species {
        genes: &[(SIZE, "sizeSmaller"), (LIFESPAN, "lifespanShort")],
        ..s("lepiGozoraAzure", "Gozora Azure", "gozora", "Celastrina", 6844647, 0.2)
    },
    tropical(Species {
        dominant: false,
        genes: &[(SPEED, "speedSlower"), (SIZE, "sizeLarge"), (FERTILITY, "i10d"), (METABOLISM, "i8d"), (LIFESPAN, "lifespanShorter"), (HEAT_TOLERANCE, "toleranceDown1"), (WET_TOLERANCE, "toleranceDown1")],
        ..s("lepiCitrusSwallow", "Citrus Swallowtail", "demodocus", "Papilio", 15393673, 1.0)
    }),
    tropical(Species {
        genes: &[(SIZE, "sizeLarge"), (LIFESPAN, "lifespanNormal"), (FERTILITY, "i5d"), (HEAT_TOLERANCE, "toleranceDown1"), (WET_TOLERANCE, "toleranceDown1")],
        ..s("lepiEmeraldPeacock", "Emerald Peacock", "palinurus", "Papilio", 8191616, 0.1)
    }),
    tropical(Species {
        dominant: false,
        genes: &[(SPEED, "speedSlower"), (SIZE, "sizeLarge"), (LIFESPAN, "lifespanShortest")],
        ..s("lepiThoasSwallow", "Thoas Swallowtail", "thoas", "Papilio", 15386499, 0.2)
    }),
    Species { genes: &[(SIZE, "sizeAverage")], ..s("lepiSpicebush", "Spicebush Swallowtail", "troilus", "Papilio", 15662847, 0.5) },
    Species {
        genes: &[(SPEED, "speedSlow"), (SIZE, "sizeLarge"), (LIFESPAN, "lifespanShorter"), (HEAT_TOLERANCE, "toleranceDown1"), (WET_TOLERANCE, "toleranceDown1")],
        ..s("lepiBlackSwallow", "Black Swallowtail", "polyxenes", "Papilio", 15386499, 1.0)
    },
    Species {
        genes: &[(SPEED, "speedSlower"), (SIZE, "sizeAverage")],
        ..s("lepiZebraSwallow", "Zebra Swallowtail", "marcellus", "Protographium", 15400703, 0.5)
    },
    Species {
        temperature: Temperature::Warm,
        genes: &[(SIZE, "sizeSmaller"), (LIFESPAN, "lifespanShort"), (FERTILITY, "i5d"), (HEAT_TOLERANCE, "toleranceDown1")],
        ..s("lepiGlasswing", "Glasswing", "oto", "Greta", 5781298, 0.1)
    },
    Species { genes: &[(FERTILITY, "i2d")], ..s("lepiSpeckledWood", "Speckled Wood", "aegeria", "Pararge", 9728581, 1.0) },
    Species { genes: &[(FERTILITY, "i2d")], ..s("lepiMSpeckledWood", "Madeiran Speckled Wood", "xiphia", "Pararge", 4204825, 0.5) },
    Species { genes: &[(FERTILITY, "i2d")], ..s("lepiCSpeckledWood", "Canary Speckled Wood", "xiphioides", "Pararge", 5322538, 0.5) },
    tropical(Species {
        genes: &[(SIZE, "sizeLarger"), (LIFESPAN, "lifespanShortest"), (FERTILITY, "i2d")],
        ..s("lepiMBlueMorpho", "Menelaus Blue Morpho", "menelaus", "Morpho", 7528957, 0.5)
    }),
    tropical(Species {
        genes: &[(SIZE, "sizeLarger"), (LIFESPAN, "lifespanShortest"), (FERTILITY, "i2d")],
        ..s("lepiPBlueMorpho", "Peleides Blue Morpho", "peleides", "Morpho", 7261416, 0.25)
    }),
    tropical(Species {
        genes: &[(SIZE, "sizeLarger"), (LIFESPAN, "lifespanShortest"), (FERTILITY, "i2d")],
        ..s("lepiRBlueMorpho", "Rhetenor Blue Morpho", "rhetenor", "Morpho", 48888, 0.1)
    }),
    Species { genes: &[(SPEED, "speedSlower")], ..s("lepiComma", "Comma", "c-album", "Polygonia", 16291077, 0.3) },
    tropical(Species { genes: &[(SIZE, "sizeLarge")], ..s("lepiBatesia", "Painted Beauty", "hypochlora", "Batesia", 16676707, 0.3) }),
    Species {
        genes: &[(SIZE, "sizeAverage"), (METABOLISM, "i5d")],
        ..s("lepiBlueWing", "Blue Wing", "ethusa", "Myscelia", 3838924, 0.3)
    },
    Species { genes: &[(SIZE, "sizeAverage")], ..s("lepiMonarch", "Monarch", "plexippus", "Danaus", 16754466, 0.2) },
    Species {
        temperature: Temperature::Cold,
        genes: &[(HEAT_TOLERANCE, "toleranceBoth1")],
        ..s("lepiBlueDuke", "Blue Duke", "durga", "Bassarona", 3162688, 0.5)
    },
    Species { genes: &[(SIZE, "sizeAverage")], ..s("lepiGlassyTiger", "Glassy Tiger", "aglea", "Parantica", 5978421, 0.3) },
    s("lepiPostman", "Postman", "melpomene", "Heliconius", 16199725, 0.3),
    tropical(Species {
        genes: &[(SIZE, "sizeAverage"), (HEAT_TOLERANCE, "toleranceDown1"), (WET_TOLERANCE, "toleranceDown1")],
        ..s("lepiMalachite", "Malachite", "stelenes", "Siproeta", 12451667, 0.5)
    }),
    Species {
        genes: &[(HEAT_TOLERANCE, "toleranceUp1"), (WET_TOLERANCE, "toleranceUp1")],
        ..s("lepiLLacewing", "Leopard Lacewing", "cyane", "Cethosia", 16484870, 0.7)
    },
    Species {
        genes: &[(SPEED, "speedSlower"), (SIZE, "sizeSmaller")],
        ..s("lepiDianaFrit", "Diana Fritillary", "diana", "Speyeria", 16755717, 0.6)
    },
    moth(Species { genes: &[(SIZE, "sizeSmallest")], ..s("mothLatticedHeath", "Latticed Heath", "clathrata", "Chiasmia", 15921342, 0.5) }),
    moth(Species { dominant: false, genes: &[(SIZE, "sizeLargest")], ..s("mothAtlas", "Atlas Moth", "atlas", "Attacus", 14249533, 0.1) }),
];
