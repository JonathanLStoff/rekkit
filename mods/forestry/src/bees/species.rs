//! The tables of `BeeDefinition` and `BeeBranchDefinition`, and the three species only 1.4.7 has.

use super::slot::{
    CAVE_DWELLING, EFFECT, FERTILITY, FLOWERING, FLOWERS, HEAT_TOLERANCE, LIFESPAN, NOCTURNAL,
    SPEED, TERRITORY, TOLERANT_FLYER, WET_TOLERANCE,
};
use super::{Branch, Condition, Jubilance, Land, Mutation, Species};
use crate::genetics::climate::{Humidity, Temperature};

/// A secret, counted species of the plainest climate that makes nothing.
const fn s(
    uid: &'static str,
    name: &'static str,
    binomial: &'static str,
    branch: &'static str,
    dominant: bool,
    colours: [u32; 2],
) -> Species {
    Species {
        uid,
        name,
        binomial,
        authority: "Sengir",
        branch,
        dominant,
        colours,
        temperature: Temperature::Normal,
        humidity: Humidity::Normal,
        nocturnal: false,
        glint: false,
        secret: true,
        counted: true,
        jubilance: Jubilance::Climate,
        products: &[],
        specialties: &[],
        genes: &[],
    }
}

/// Forest first, then in `BeeDefinition`'s order, then 1.4.7's own.
#[rustfmt::skip]
pub static SPECIES: &[Species] = &[
    Species {
        secret: false,
        products: &[("forestry:honey_comb", 0.3)],
        genes: &[(FLOWERING, "floweringSlower"), (FERTILITY, "fertilityHigh")],
        ..s("speciesForest", "Forest", "nigrocincta", "HONEY", true, [1691884, 16768022])
    },
    Species {
        secret: false,
        products: &[("forestry:honey_comb", 0.3)],
        genes: &[(FLOWERING, "floweringSlower")],
        ..s("speciesMeadows", "Meadows", "florea", "HONEY", true, [15667998, 16768022])
    },
    Species {
        products: &[("forestry:honey_comb", 0.35)],
        genes: &[(SPEED, "speedSlower")],
        ..s("speciesCommon", "Common", "cerana", "HONEY", true, [11711154, 16768022])
    },
    Species {
        products: &[("forestry:honey_comb", 0.4)],
        genes: &[(SPEED, "speedFast"), (LIFESPAN, "lifespanShortest")],
        ..s("speciesCultivated", "Cultivated", "mellifera", "HONEY", true, [5715180, 16768022])
    },
    Species {
        products: &[("forestry:dripping_comb", 0.2)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanShort"), (FLOWERING, "floweringSlow")],
        ..s("speciesNoble", "Noble", "nobilis", "NOBLE", false, [15505945, 16768022])
    },
    Species {
        products: &[("forestry:dripping_comb", 0.3)],
        genes: &[(SPEED, "speedNormal"), (LIFESPAN, "lifespanShortened"), (FERTILITY, "fertilityMaximum")],
        ..s("speciesMajestic", "Majestic", "regalis", "NOBLE", true, [8323072, 16768022])
    },
    Species {
        glint: true,
        products: &[("forestry:dripping_comb", 0.2), ("forestry:royal_jelly", 0.15)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanNormal"), (EFFECT, "effectBeatific")],
        ..s("speciesImperial", "Imperial", "imperatorius", "NOBLE", false, [10739759, 16768022])
    },
    Species {
        products: &[("forestry:stringy_comb", 0.2)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanShort"), (FLOWERING, "floweringSlow")],
        ..s("speciesDiligent", "Diligent", "sedulus", "INDUSTRIOUS", false, [12720620, 16768022])
    },
    Species {
        products: &[("forestry:stringy_comb", 0.3)],
        genes: &[(SPEED, "speedNormal"), (LIFESPAN, "lifespanShortened")],
        ..s("speciesUnweary", "Unweary", "assiduus", "INDUSTRIOUS", true, [1698906, 16768022])
    },
    Species {
        glint: true,
        products: &[("forestry:stringy_comb", 0.2), ("forestry:pollen_cluster", 0.15)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanNormal"), (FLOWERING, "floweringFast")],
        ..s("speciesIndustrious", "Industrious", "industria", "INDUSTRIOUS", false, [16777215, 16768022])
    },
    Species {
        glint: true,
        products: &[("forestry:cocoa_comb", 0.2)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanNormal"), (NOCTURNAL, "boolTrue"), (CAVE_DWELLING, "boolTrue")],
        ..s("speciesSteadfast", "Steadfast", "legio", "HEROIC", false, [5057301, 16768022])
    },
    Species {
        products: &[("forestry:cocoa_comb", 0.3)],
        specialties: &[("minecraft:sugar", 0.15)],
        genes: &[(SPEED, "speedSlow"), (LIFESPAN, "lifespanLong"), (NOCTURNAL, "boolTrue"), (CAVE_DWELLING, "boolTrue")],
        ..s("speciesValiant", "Valiant", "centurio", "HEROIC", true, [6450141, 16768022])
    },
    Species {
        glint: true,
        products: &[("forestry:cocoa_comb", 0.4)],
        genes: &[(SPEED, "speedSlow"), (LIFESPAN, "lifespanLong"), (NOCTURNAL, "boolTrue"), (CAVE_DWELLING, "boolTrue"), (EFFECT, "effectHeroic")],
        ..s("speciesHeroic", "Heroic", "kraphti", "HEROIC", false, [11785700, 16768022])
    },
    Species {
        temperature: Temperature::Hellish,
        humidity: Humidity::Arid,
        products: &[("forestry:simmering_comb", 0.45)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanNormal"), (EFFECT, "effectAggressive")],
        ..s("speciesSinister", "Sinister", "caecus", "INFERNAL", false, [11785700, 10101539])
    },
    Species {
        temperature: Temperature::Hellish,
        humidity: Humidity::Arid,
        products: &[("forestry:simmering_comb", 0.55), ("forestry:ash", 0.15)],
        genes: &[(SPEED, "speedNormal"), (LIFESPAN, "lifespanLong"), (EFFECT, "effectAggressive")],
        ..s("speciesFiendish", "Fiendish", "diabolus", "INFERNAL", true, [14139109, 10101539])
    },
    Species {
        glint: true,
        temperature: Temperature::Hellish,
        humidity: Humidity::Arid,
        products: &[("forestry:simmering_comb", 0.45), ("minecraft:glowstone_dust", 0.15)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanLonger"), (EFFECT, "effectIgnition")],
        ..s("speciesDemonic", "Demonic", "draco", "INFERNAL", false, [16049152, 10101539])
    },
    Species {
        secret: false,
        temperature: Temperature::Hot,
        humidity: Humidity::Arid,
        products: &[("forestry:parched_comb", 0.2)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanShort")],
        ..s("speciesModest", "Modest", "modicus", "AUSTERE", false, [12959366, 16768022])
    },
    Species {
        temperature: Temperature::Hot,
        humidity: Humidity::Arid,
        products: &[("forestry:parched_comb", 0.3)],
        genes: &[(SPEED, "speedNormal"), (LIFESPAN, "lifespanLong")],
        ..s("speciesFrugal", "Frugal", "permodestus", "AUSTERE", true, [15260849, 16768022])
    },
    Species {
        glint: true,
        temperature: Temperature::Hot,
        humidity: Humidity::Arid,
        products: &[("forestry:parched_comb", 0.2)],
        specialties: &[("forestry:powdery_comb", 0.5)],
        genes: &[(SPEED, "speedSlowest"), (LIFESPAN, "lifespanLonger"), (HEAT_TOLERANCE, "toleranceDown2"), (EFFECT, "effectCreeper")],
        ..s("speciesAustere", "Austere", "correpere", "AUSTERE", false, [16775874, 16768022])
    },
    Species {
        secret: false,
        temperature: Temperature::Warm,
        humidity: Humidity::Damp,
        products: &[("forestry:silky_comb", 0.2)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanShort")],
        ..s("speciesTropical", "Tropical", "mendelia", "TROPICAL", false, [3637280, 16768022])
    },
    Species {
        temperature: Temperature::Warm,
        humidity: Humidity::Damp,
        products: &[("forestry:silky_comb", 0.3)],
        genes: &[(SPEED, "speedNormal"), (LIFESPAN, "lifespanLong")],
        ..s("speciesExotic", "Exotic", "darwini", "TROPICAL", true, [3164419, 16768022])
    },
    Species {
        glint: true,
        temperature: Temperature::Warm,
        humidity: Humidity::Damp,
        products: &[("forestry:silky_comb", 0.2)],
        genes: &[(SPEED, "speedSlowest"), (LIFESPAN, "lifespanLonger"), (HEAT_TOLERANCE, "toleranceBoth2"), (EFFECT, "effectExploration")],
        ..s("speciesEdenic", "Edenic", "humboldti", "TROPICAL", false, [3751181, 16768022])
    },
    Species {
        temperature: Temperature::Cold,
        products: &[("forestry:mysterious_comb", 0.3)],
        ..s("speciesEnded", "Ender", "notchi", "END", false, [14711290, 14278302])
    },
    Species {
        temperature: Temperature::Cold,
        products: &[("forestry:mysterious_comb", 0.5)],
        genes: &[(EFFECT, "effectReanimation")],
        ..s("speciesSpectral", "Spectral", "idolum", "END", true, [11111405, 14278302])
    },
    Species {
        glint: true,
        temperature: Temperature::Cold,
        products: &[("forestry:mysterious_comb", 0.4)],
        genes: &[(SPEED, "speedSlowest"), (LIFESPAN, "lifespanLongest"), (EFFECT, "effectResurrection")],
        ..s("speciesPhantasmal", "Phantasmal", "lemur", "END", false, [13369594, 14278302])
    },
    Species {
        secret: false,
        temperature: Temperature::Icy,
        products: &[("forestry:frozen_comb", 0.3)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanShort"), (FERTILITY, "fertilityMaximum")],
        ..s("speciesWintry", "Wintry", "brumalis", "FROZEN", false, [10551240, 14349811])
    },
    Species {
        temperature: Temperature::Icy,
        products: &[("forestry:frozen_comb", 0.2), ("forestry:ice_shard", 0.2)],
        genes: &[(SPEED, "speedSlow"), (LIFESPAN, "lifespanShort")],
        ..s("speciesIcy", "Icy", "coagulis", "FROZEN", true, [10551295, 14349811])
    },
    Species {
        glint: true,
        temperature: Temperature::Icy,
        products: &[("forestry:frozen_comb", 0.2), ("forestry:ice_shard", 0.4)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanShort")],
        ..s("speciesGlacial", "Glacial", "glacialis", "FROZEN", false, [15728639, 14349811])
    },
    Species {
        counted: false,
        products: &[("forestry:irradiated_comb", 0.25)],
        genes: &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanNormal")],
        ..s("speciesVindictive", "Vindictive", "ultio", "VENGEFUL", false, [15400947, 16768022])
    },
    Species {
        counted: false,
        products: &[("forestry:irradiated_comb", 0.4)],
        genes: &[(SPEED, "speedNormal"), (LIFESPAN, "lifespanLonger")],
        ..s("speciesVengeful", "Vengeful", "punire", "VENGEFUL", false, [12770816, 16768022])
    },
    Species {
        glint: true,
        counted: false,
        products: &[("forestry:irradiated_comb", 0.4)],
        genes: &[(SPEED, "speedSlowest"), (LIFESPAN, "lifespanLongest")],
        ..s("speciesAvenging", "Avenging", "hostimentum", "VENGEFUL", false, [14548736, 16768022])
    },
    Species {
        glint: true,
        counted: false,
        products: &[("forestry:silky_comb", 0.3), ("minecraft:egg", 0.1)],
        genes: &[(EFFECT, "effectFestiveEaster")],
        ..s("speciesLeporine", "Leporine", "lepus", "FESTIVE", false, [16711567, 3987287])
    },
    Species {
        glint: true,
        counted: false,
        temperature: Temperature::Icy,
        products: &[("forestry:frozen_comb", 0.3), ("forestry:ice_shard", 0.2)],
        genes: &[(NOCTURNAL, "boolTrue"), (EFFECT, "effectSnowing")],
        ..s("speciesMerry", "Merry", "feliciter", "FESTIVE", false, [16777215, 13893632])
    },
    Species {
        glint: true,
        counted: false,
        temperature: Temperature::Icy,
        products: &[("forestry:frozen_comb", 0.3), ("forestry:ice_shard", 0.2)],
        genes: &[(NOCTURNAL, "boolTrue"), (EFFECT, "effectDrunkard")],
        ..s("speciesTipsy", "Tipsy", "ebrius", "FESTIVE", false, [16777215, 12720620])
    },
    Species {
        glint: true,
        counted: false,
        products: &[("forestry:honey_comb", 0.4), ("minecraft:cookie", 0.15)],
        specialties: &[("minecraft:skeleton_skull", 0.02), ("minecraft:zombie_head", 0.02), ("minecraft:player_head", 0.02), ("minecraft:creeper_head", 0.02)],
        genes: &[(NOCTURNAL, "boolTrue"), (TOLERANT_FLYER, "boolTrue"), (FLOWERS, "flowersGourd")],
        ..s("speciesTricky", "Tricky", "libita", "FESTIVE", false, [4800827, 16738816])
    },
    Species {
        products: &[("forestry:wheaten_comb", 0.2)],
        ..s("speciesRural", "Rural", "rustico", "AGRARIAN", false, [16711567, 16768022])
    },
    Species {
        products: &[("forestry:wheaten_comb", 0.27)],
        genes: &[(SPEED, "speedSlow"), (TERRITORY, "territoryLarge")],
        ..s("speciesFarmerly", "Farmerly", "arator", "AGRARIAN", true, [13866792, 16768022])
    },
    Species {
        glint: true,
        products: &[("forestry:wheaten_comb", 0.35)],
        genes: &[(SPEED, "speedSlow"), (WET_TOLERANCE, "toleranceBoth2"), (EFFECT, "effectFertile"), (TERRITORY, "territoryLarge")],
        ..s("speciesAgrarian", "Agrarian", "arator", "AGRARIAN", true, [16763509, 16769095])
    },
    Species {
        secret: false,
        humidity: Humidity::Damp,
        products: &[("forestry:mossy_comb", 0.3)],
        ..s("speciesMarshy", "Marshy", "adorasti", "BOGGY", true, [5531174, 16768022])
    },
    Species {
        humidity: Humidity::Damp,
        products: &[("forestry:mossy_comb", 0.36)],
        genes: &[(FERTILITY, "fertilityMaximum"), (TOLERANT_FLYER, "boolTrue"), (NOCTURNAL, "boolTrue")],
        ..s("speciesMiry", "Miry", "humidium", "BOGGY", true, [9613122, 16768022])
    },
    Species {
        humidity: Humidity::Damp,
        products: &[("forestry:mossy_comb", 0.39)],
        specialties: &[("forestry:peat", 0.08)],
        genes: &[(TOLERANT_FLYER, "boolTrue"), (NOCTURNAL, "boolTrue"), (EFFECT, "effectMycophilic"), (TERRITORY, "territoryLarger")],
        ..s("speciesBoggy", "Boggy", "paluster", "BOGGY", true, [6916424, 16768022])
    },
    Species {
        jubilance: Jubilance::Hermit,
        products: &[("forestry:wheaten_comb", 0.3)],
        specialties: &[("forestry:mellow_comb", 0.1)],
        ..s("speciesMonastic", "Monastic", "monachus", "MONASTIC", false, [4339484, 16775094])
    },
    Species {
        jubilance: Jubilance::Hermit,
        specialties: &[("forestry:mellow_comb", 0.2)],
        genes: &[(FLOWERING, "floweringFastest")],
        ..s("speciesSecluded", "Secluded", "contractus", "MONASTIC", true, [8087092, 16775094])
    },
    Species {
        glint: true,
        jubilance: Jubilance::Hermit,
        specialties: &[("forestry:mellow_comb", 0.2)],
        genes: &[(FLOWERING, "floweringFastest"), (EFFECT, "effectRepulsion")],
        ..s("speciesHermitic", "Hermitic", "anachoreta", "MONASTIC", false, [16766060, 16775094])
    },
    Species {
        counted: false,
        jubilance: Jubilance::Never,
        products: &[("forestry:honey_comb", 1.0)],
        specialties: &[("forestry:reddened_comb", 1.0)],
        ..s("speciesReddened", "Reddened", "xenophos", "REDDENED", false, [16302529, 2494249])
    },
    Species {
        counted: false,
        jubilance: Jubilance::Never,
        products: &[("forestry:honey_comb", 1.0)],
        specialties: &[("forestry:darkened_comb", 1.0)],
        ..s("speciesDarkened", "Darkened", "pahimas", "REDDENED", false, [14139109, 2494249])
    },
    Species {
        counted: false,
        jubilance: Jubilance::Never,
        products: &[("forestry:honey_comb", 1.0)],
        specialties: &[("forestry:omega_comb", 1.0)],
        ..s("speciesOmega", "Omega", "slopokis", "REDDENED", false, [16711567, 2494249])
    },
];

const fn b(
    name: &'static str,
    scientific: &'static str,
    genes: &'static [(usize, &'static str)],
) -> Branch {
    Branch {
        name,
        scientific,
        genes,
    }
}

#[rustfmt::skip]
pub static BRANCHES: &[Branch] = &[
    b("HONEY", "Apis", &[]),
    b("NOBLE", "Probapis", &[]),
    b("INDUSTRIOUS", "Industrapis", &[]),
    b("HEROIC", "Herapis", &[]),
    b("INFERNAL", "Diapis", &[(HEAT_TOLERANCE, "toleranceDown2"), (NOCTURNAL, "boolTrue"), (FLOWERS, "flowersNether"), (FLOWERING, "floweringAverage")]),
    b("AUSTERE", "Modapis", &[(HEAT_TOLERANCE, "toleranceBoth1"), (WET_TOLERANCE, "toleranceDown1"), (NOCTURNAL, "boolTrue"), (FLOWERS, "flowersCacti")]),
    b("TROPICAL", "Caldapis", &[(HEAT_TOLERANCE, "toleranceUp1"), (WET_TOLERANCE, "toleranceUp1"), (FLOWERS, "flowersJungle"), (EFFECT, "effectMiasmic")]),
    b("END", "Finapis", &[
        (FERTILITY, "fertilityLow"), (SPEED, "speedSlower"), (LIFESPAN, "lifespanLonger"), (HEAT_TOLERANCE, "toleranceUp1"),
        (TERRITORY, "territoryLarge"), (FLOWERS, "flowersEnd"), (NOCTURNAL, "boolTrue"), (EFFECT, "effectMisanthrope"),
    ]),
    b("FROZEN", "Coagapis", &[(HEAT_TOLERANCE, "toleranceUp1"), (WET_TOLERANCE, "toleranceBoth1"), (FLOWERS, "flowersSnow"), (EFFECT, "effectGlacial")]),
    b("VENGEFUL", "Punapis", &[(TERRITORY, "territoryLargest"), (EFFECT, "effectRadioactive")]),
    b("FESTIVE", "Festapis", &[(SPEED, "speedSlower"), (HEAT_TOLERANCE, "toleranceBoth2"), (WET_TOLERANCE, "toleranceBoth1"), (LIFESPAN, "lifespanNormal")]),
    b("AGRARIAN", "Rustapis", &[(SPEED, "speedSlower"), (LIFESPAN, "lifespanShorter"), (FLOWERS, "flowersWheat"), (FLOWERING, "floweringFaster")]),
    b("BOGGY", "Paludapis", &[(FLOWERS, "flowersMushrooms"), (FLOWERING, "floweringSlower"), (HEAT_TOLERANCE, "toleranceBoth1")]),
    b("MONASTIC", "Monapis", &[
        (SPEED, "speedSlower"), (LIFESPAN, "lifespanLong"), (FERTILITY, "fertilityLow"), (FLOWERING, "floweringFaster"),
        (WET_TOLERANCE, "toleranceBoth1"), (HEAT_TOLERANCE, "toleranceBoth1"), (CAVE_DWELLING, "boolTrue"), (FLOWERS, "flowersWheat"),
    ]),
    // 1.4.7's branch of its own three species.
    b("REDDENED", "Rubapis", &[]),
];

/// The flower and effect alleles, (uid, dominant).
#[rustfmt::skip]
pub static ALLELES: &[(&str, bool)] = &[
    ("flowersVanilla", true), ("flowersNether", false), ("flowersCacti", false), ("flowersMushrooms", false),
    ("flowersEnd", false), ("flowersJungle", false), ("flowersSnow", true), ("flowersWheat", true), ("flowersGourd", true),
    ("effectNone", true), ("effectAggressive", true), ("effectHeroic", false), ("effectBeatific", false),
    ("effectMiasmic", false), ("effectMisanthrope", true), ("effectGlacial", false), ("effectRadioactive", true),
    ("effectCreeper", true), ("effectIgnition", false), ("effectExploration", false), ("effectFestiveEaster", true),
    ("effectSnowing", false), ("effectDrunkard", false), ("effectReanimation", true), ("effectResurrection", true),
    ("effectRepulsion", false), ("effectFertile", false), ("effectMycophilic", true),
];

/// A mutation anyone can find, anywhere.
const fn m(one: &'static str, two: &'static str, result: &'static str, chance: f32) -> Mutation {
    Mutation {
        parents: [one, two],
        result,
        chance,
        conditions: &[],
        secret: false,
    }
}

const NETHER: &[Condition] = &[Condition::Biome(Land::Nether)];
const PLAINS: &[Condition] = &[Condition::Biome(Land::Plains)];
const PARCHED: &[Condition] = &[
    Condition::Heat(Temperature::Hot, Temperature::Hellish),
    Condition::Wet(Humidity::Arid, Humidity::Arid),
];
const FROZEN: &[Condition] = &[Condition::Heat(Temperature::Icy, Temperature::Cold)];
const BOGGY: &[Condition] = &[
    Condition::Heat(Temperature::Warm, Temperature::Warm),
    Condition::Wet(Humidity::Damp, Humidity::Damp),
];

#[rustfmt::skip]
pub static MUTATIONS: &[Mutation] = &[
    m("speciesForest", "speciesMeadows", "speciesCommon", 15.0),
    m("speciesForest", "speciesModest", "speciesCommon", 15.0),
    m("speciesForest", "speciesTropical", "speciesCommon", 15.0),
    m("speciesForest", "speciesWintry", "speciesCommon", 15.0),
    m("speciesForest", "speciesMarshy", "speciesCommon", 15.0),
    m("speciesMeadows", "speciesModest", "speciesCommon", 15.0),
    m("speciesMeadows", "speciesTropical", "speciesCommon", 15.0),
    m("speciesMeadows", "speciesWintry", "speciesCommon", 15.0),
    m("speciesMeadows", "speciesMarshy", "speciesCommon", 15.0),
    m("speciesModest", "speciesTropical", "speciesCommon", 15.0),
    m("speciesModest", "speciesWintry", "speciesCommon", 15.0),
    m("speciesModest", "speciesMarshy", "speciesCommon", 15.0),
    m("speciesTropical", "speciesWintry", "speciesCommon", 15.0),
    m("speciesTropical", "speciesMarshy", "speciesCommon", 15.0),
    m("speciesWintry", "speciesMarshy", "speciesCommon", 15.0),
    m("speciesCommon", "speciesForest", "speciesCultivated", 12.0),
    m("speciesCommon", "speciesMeadows", "speciesCultivated", 12.0),
    m("speciesCommon", "speciesModest", "speciesCultivated", 12.0),
    m("speciesCommon", "speciesTropical", "speciesCultivated", 12.0),
    m("speciesCommon", "speciesWintry", "speciesCultivated", 12.0),
    m("speciesCommon", "speciesMarshy", "speciesCultivated", 12.0),
    m("speciesCommon", "speciesCultivated", "speciesNoble", 10.0),
    m("speciesNoble", "speciesCultivated", "speciesMajestic", 8.0),
    m("speciesNoble", "speciesMajestic", "speciesImperial", 8.0),
    m("speciesCommon", "speciesCultivated", "speciesDiligent", 10.0),
    m("speciesDiligent", "speciesCultivated", "speciesUnweary", 8.0),
    m("speciesDiligent", "speciesUnweary", "speciesIndustrious", 8.0),
    Mutation { conditions: &[Condition::Biome(Land::Forest)], ..m("speciesSteadfast", "speciesValiant", "speciesHeroic", 6.0) },
    Mutation { conditions: NETHER, ..m("speciesCultivated", "speciesModest", "speciesSinister", 60.0) },
    Mutation { conditions: NETHER, ..m("speciesCultivated", "speciesTropical", "speciesSinister", 60.0) },
    Mutation { conditions: NETHER, ..m("speciesSinister", "speciesCultivated", "speciesFiendish", 40.0) },
    Mutation { conditions: NETHER, ..m("speciesSinister", "speciesModest", "speciesFiendish", 40.0) },
    Mutation { conditions: NETHER, ..m("speciesSinister", "speciesTropical", "speciesFiendish", 40.0) },
    Mutation { conditions: NETHER, ..m("speciesSinister", "speciesFiendish", "speciesDemonic", 25.0) },
    Mutation { conditions: PARCHED, ..m("speciesModest", "speciesSinister", "speciesFrugal", 16.0) },
    Mutation { conditions: PARCHED, ..m("speciesModest", "speciesFiendish", "speciesFrugal", 10.0) },
    Mutation { conditions: PARCHED, ..m("speciesModest", "speciesFrugal", "speciesAustere", 8.0) },
    m("speciesAustere", "speciesTropical", "speciesExotic", 12.0),
    m("speciesExotic", "speciesTropical", "speciesEdenic", 8.0),
    m("speciesHermitic", "speciesEnded", "speciesSpectral", 4.0),
    m("speciesSpectral", "speciesEnded", "speciesPhantasmal", 2.0),
    Mutation { conditions: FROZEN, ..m("speciesIndustrious", "speciesWintry", "speciesIcy", 12.0) },
    Mutation { conditions: FROZEN, ..m("speciesIcy", "speciesWintry", "speciesGlacial", 8.0) },
    Mutation { secret: true, ..m("speciesMonastic", "speciesDemonic", "speciesVindictive", 4.0) },
    Mutation { secret: true, ..m("speciesDemonic", "speciesVindictive", "speciesVengeful", 8.0) },
    Mutation { secret: true, ..m("speciesMonastic", "speciesVindictive", "speciesVengeful", 8.0) },
    m("speciesVengeful", "speciesVindictive", "speciesAvenging", 4.0),
    Mutation { secret: true, conditions: &[Condition::Dates((3, 29), (4, 15))], ..m("speciesMeadows", "speciesForest", "speciesLeporine", 10.0) },
    Mutation { secret: true, conditions: &[Condition::Dates((12, 21), (12, 27))], ..m("speciesWintry", "speciesForest", "speciesMerry", 10.0) },
    Mutation { secret: true, conditions: &[Condition::Dates((12, 27), (1, 2))], ..m("speciesWintry", "speciesMeadows", "speciesTipsy", 10.0) },
    Mutation { secret: true, conditions: &[Condition::Dates((10, 15), (11, 3))], ..m("speciesSinister", "speciesCommon", "speciesTricky", 10.0) },
    Mutation { conditions: PLAINS, ..m("speciesMeadows", "speciesDiligent", "speciesRural", 12.0) },
    Mutation { conditions: PLAINS, ..m("speciesRural", "speciesUnweary", "speciesFarmerly", 10.0) },
    Mutation { conditions: PLAINS, ..m("speciesFarmerly", "speciesIndustrious", "speciesAgrarian", 6.0) },
    Mutation { conditions: BOGGY, ..m("speciesMarshy", "speciesNoble", "speciesMiry", 15.0) },
    Mutation { conditions: BOGGY, ..m("speciesMarshy", "speciesMiry", "speciesBoggy", 9.0) },
    m("speciesMonastic", "speciesAustere", "speciesSecluded", 12.0),
    m("speciesMonastic", "speciesSecluded", "speciesHermitic", 8.0),
    // Darkened, Reddened and Omega are bred only through Equivalent Exchange, for EMC: no plain mutation gives them.
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bees::slot;

    #[test]
    fn tables_hold() {
        let known = |uid: &str| assert!(crate::genetics::allele(uid).is_some(), "{uid}");
        let genes = SPECIES.iter().map(|species| species.genes);
        for (at, uid) in genes.chain(BRANCHES.iter().map(|b| b.genes)).flatten() {
            assert!(*at < slot::COUNT, "{uid}");
            known(uid);
        }
        for species in SPECIES {
            assert!(BRANCHES.iter().any(|b| b.name == species.branch));
        }
        for mutation in MUTATIONS {
            mutation.parents.iter().for_each(|uid| known(uid));
            known(mutation.result);
        }
    }
}
