pub type Ring = [Option<&'static str>; 6];

pub struct Recipe {
    pub entity: &'static str,
    pub orb_level: u8,
    pub rings: [Ring; 3],
}

pub const KNOWN_ENTITIES: &[&str] = &[
    "blood_rust:fallen_angel",
    "blood_rust:lower_guardian",
    "blood_rust:bile_demon",
    "blood_rust:winged_fire_demon",
    "blood_rust:small_earth_golem",
    "blood_rust:ice_demon",
    "blood_rust:boulder_fist",
    "blood_rust:shade",
    "blood_rust:air_elemental",
    "blood_rust:water_elemental",
    "blood_rust:earth_elemental",
    "blood_rust:fire_elemental",
    "blood_rust:shade_elemental",
    "blood_rust:holy_elemental",
    "blood_rust:minor_demon_grunt",
    "blood_rust:minor_demon_grunt_fire",
    "blood_rust:minor_demon_grunt_ice",
    "blood_rust:minor_demon_grunt_earth",
    "blood_rust:minor_demon_grunt_wind",
    "blood_rust:minor_demon_grunt_guardian",
    "blood_rust:minor_demon_grunt_guardian_fire",
    "blood_rust:minor_demon_grunt_guardian_ice",
    "blood_rust:minor_demon_grunt_guardian_earth",
    "blood_rust:minor_demon_grunt_guardian_wind",
];

const SANCTUS: &str = "blood_rust:sanctus";
const AETHER: &str = "blood_rust:aether";
const TERRAE: &str = "blood_rust:terrae";
const AQUASALUS: &str = "blood_rust:aquasalus";
const CRYSTALLOS: &str = "blood_rust:crystallos";
const INCENDIUM: &str = "blood_rust:incendium";
const CREPITOUS: &str = "blood_rust:crepitous";
const MAGICALES: &str = "blood_rust:magicales";

const TENEBRAE: &str = "blood_rust:tenebrae";

const COBBLESTONE: &str = "minecraft:cobblestone";

const IRON: &str = "minecraft:iron_ingot";

const IRON_BLOCK: &str = "minecraft:iron_block";

const DIAMOND: &str = "minecraft:diamond";

const GLASS: &str = "minecraft:glass";

const NETHERRACK: &str = "minecraft:netherrack";

const GOLD_NUGGET: &str = "minecraft:gold_nugget";

const GOLD_BLOCK: &str = "minecraft:gold_block";

const COAL_BLOCK: &str = "minecraft:coal_block";

const CLAY_BALL: &str = "minecraft:clay_ball";

const BONE: &str = "minecraft:bone";

const GLASS_BOTTLE: &str = "minecraft:glass_bottle";
const POISONOUS_POTATO: &str = "minecraft:poisonous_potato";
const PORKCHOP: &str = "minecraft:porkchop";
const EGG: &str = "minecraft:egg";
const BEEF: &str = "minecraft:beef";
const FIRE_CHARGE: &str = "minecraft:fire_charge";
const COOKED_BEEF: &str = "minecraft:cooked_beef";

pub const RECIPES: &[Recipe] = &[
    Recipe {
        entity: "blood_rust:fallen_angel",
        orb_level: 4,
        rings: [
            [
                Some(SANCTUS),
                Some(SANCTUS),
                Some(SANCTUS),
                Some(AETHER),
                Some(TENEBRAE),
                Some(TERRAE),
            ],
            [None; 6],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:lower_guardian",
        orb_level: 4,
        rings: [
            [
                Some(COBBLESTONE),
                Some(COBBLESTONE),
                Some(TERRAE),
                Some(TENEBRAE),
                Some(IRON),
                Some(GOLD_NUGGET),
            ],
            [None; 6],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:bile_demon",
        orb_level: 5,
        rings: [
            [
                Some(POISONOUS_POTATO),
                Some(TENEBRAE),
                Some(TERRAE),
                Some(PORKCHOP),
                Some(EGG),
                Some(BEEF),
            ],
            [
                Some(CREPITOUS),
                Some(CREPITOUS),
                Some(TERRAE),
                Some(IRON_BLOCK),
                Some(IRON_BLOCK),
                Some(DIAMOND),
            ],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:winged_fire_demon",
        orb_level: 5,
        rings: [
            [
                Some(AETHER),
                Some(INCENDIUM),
                Some(INCENDIUM),
                Some(INCENDIUM),
                Some(TENEBRAE),
                Some(NETHERRACK),
            ],
            [
                Some(DIAMOND),
                Some(GOLD_BLOCK),
                Some(MAGICALES),
                Some(MAGICALES),
                Some(FIRE_CHARGE),
                Some(COAL_BLOCK),
            ],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:small_earth_golem",
        orb_level: 4,
        rings: [
            [
                Some(CLAY_BALL),
                Some(TERRAE),
                Some(TERRAE),
                None,
                None,
                None,
            ],
            [None; 6],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:ice_demon",
        orb_level: 4,
        rings: [
            [
                Some(CRYSTALLOS),
                Some(CRYSTALLOS),
                Some(AQUASALUS),
                Some(CRYSTALLOS),
                Some(SANCTUS),
                Some(TERRAE),
            ],
            [None; 6],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:boulder_fist",
        orb_level: 4,
        rings: [
            [
                Some(TERRAE),
                Some(SANCTUS),
                Some(TENEBRAE),
                Some(BONE),
                Some(COOKED_BEEF),
                Some(COOKED_BEEF),
            ],
            [None; 6],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:shade",
        orb_level: 4,
        rings: [
            [
                Some(TENEBRAE),
                Some(TENEBRAE),
                Some(TENEBRAE),
                Some(AETHER),
                Some(GLASS),
                Some(GLASS_BOTTLE),
            ],
            [None; 6],
            [None; 6],
        ],
    },
    Recipe {
        entity: "blood_rust:air_elemental",
        orb_level: 4,
        rings: [[Some(AETHER); 6], [None; 6], [None; 6]],
    },
    Recipe {
        entity: "blood_rust:water_elemental",
        orb_level: 4,
        rings: [[Some(AQUASALUS); 6], [None; 6], [None; 6]],
    },
    Recipe {
        entity: "blood_rust:earth_elemental",
        orb_level: 4,
        rings: [[Some(TERRAE); 6], [None; 6], [None; 6]],
    },
    Recipe {
        entity: "blood_rust:fire_elemental",
        orb_level: 4,
        rings: [[Some(INCENDIUM); 6], [None; 6], [None; 6]],
    },
    Recipe {
        entity: "blood_rust:shade_elemental",
        orb_level: 4,
        rings: [[Some(TENEBRAE); 6], [None; 6], [None; 6]],
    },
    Recipe {
        entity: "blood_rust:holy_elemental",
        orb_level: 4,
        rings: [[Some(SANCTUS); 6], [None; 6], [None; 6]],
    },
];

pub const INTERVAL: i32 = 50;
pub const TOTAL: i32 = INTERVAL * 18;

pub fn step_slot(progress: i32) -> (usize, usize) {
    let step = (progress / INTERVAL) as usize;
    (step / 6, step % 6)
}

const OFFSETS: [([i32; 3], usize); 18] = [
    ([1, 0, -2], 1),
    ([2, 0, 0], 1),
    ([1, 0, 2], 1),
    ([-1, 0, -2], 1),
    ([-2, 0, 0], 1),
    ([-1, 0, 2], 1),
    ([3, 1, -5], 2),
    ([6, 1, 0], 2),
    ([3, 1, 5], 2),
    ([-3, 1, -5], 2),
    ([-6, 1, 0], 2),
    ([-3, 1, 5], 2),
    ([0, 2, -9], 3),
    ([7, 2, -4], 3),
    ([7, 2, 4], 3),
    ([0, 2, 9], 3),
    ([-7, 2, -4], 3),
    ([-7, 2, 4], 3),
];

pub fn pedestals(base: [i32; 3], paradigm: bool) -> [(usize, [i32; 3]); 18] {
    OFFSETS.map(|(off, ring)| {
        let o = if paradigm {
            off
        } else {
            [off[2], off[1], off[0]]
        };
        (ring - 1, [base[0] + o[0], base[1] + o[1], base[2] + o[2]])
    })
}

pub fn ring_matches(ring: &Ring, have: &[Option<String>]) -> bool {
    let mut used = [false; 6];
    for want in ring.iter().flatten() {
        match (0..6).find(|&j| !used[j] && have[j].as_deref() == Some(*want)) {
            Some(j) => used[j] = true,
            None => return false,
        }
    }
    true
}

pub fn find(orb_level: u8, have: &[[Option<String>; 6]; 3]) -> Option<usize> {
    RECIPES.iter().position(|r| {
        r.orb_level <= orb_level
            && KNOWN_ENTITIES.contains(&r.entity)
            && r.rings
                .iter()
                .zip(have)
                .all(|(ring, h)| ring_matches(ring, h))
    })
}
