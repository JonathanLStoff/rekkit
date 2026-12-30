//! The mobs on the trophies: which of the game's own mob models each one is, and how it stands
//! (`TileEntityTrophyRenderer`, and what the mobs' renderers do to a mob that never moves).

use std::f32::consts::{FRAC_PI_2, PI};

use super::trophy_kinds::Trophy;

/// How high the stand is, on which the mob is.
pub const STAND: f32 = 0.2;
/// Where a mob's model has its ground: so far below its origin, which is upside down.
pub const GROUND: f32 = 1.501;

/// One of the game's models of mobs, and the texture it wears.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub model: &'static str,
    pub sprite: &'static str,
    /// Eyes, which are bright in the dark.
    pub glows: bool,
}

/// A part of a model that does not stand as it is made.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub part: &'static str,
    /// How far it is moved, in pixels.
    pub moved: [f32; 3],
    /// Its turns about x, y and z, in radians.
    pub turned: [f32; 3],
}

/// A block the mob wears, by steps in its model's frame: a move in blocks, then degrees about y.
#[derive(Clone, Copy, Debug)]
pub struct Worn {
    pub block: &'static str,
    pub steps: &'static [([f32; 3], f32)],
    pub size: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Mob {
    pub layers: &'static [Layer],
    /// A layer one looks through.
    pub clear: Option<Layer>,
    pub poses: &'static [Pose],
    pub worn: &'static [Worn],
    /// How far its renderer lifts it, in blocks of its own size.
    pub lift: f32,
    /// How its renderer sizes it.
    pub size: f32,
}

const fn layer(model: &'static str, sprite: &'static str) -> Layer {
    Layer {
        model,
        sprite,
        glows: false,
    }
}

const fn eyes(model: &'static str, sprite: &'static str) -> Layer {
    Layer {
        model,
        sprite,
        glows: true,
    }
}

const fn turned(part: &'static str, turned: [f32; 3]) -> Pose {
    Pose {
        part,
        moved: [0.0; 3],
        turned,
    }
}

const PLAIN: Mob = Mob {
    layers: &[],
    clear: None,
    poses: &[],
    worn: &[],
    lift: 0.0,
    size: 1.0,
};

/// A zombie's arms; in the original's game also a skeleton's.
const REACHING: &[Pose] = &[
    turned("right_arm", [-FRAC_PI_2, -0.1, 0.1]),
    turned("left_arm", [-FRAC_PI_2, 0.1, -0.1]),
];

const HANGING: &[Pose] = &[
    turned("right_arm", [0.0, 0.0, 0.1]),
    turned("left_arm", [0.0, 0.0, -0.1]),
];

/// The original's bat hangs, head down: `BatAnimation.BAT_RESTING`.
const RESTING: &[Pose] = &[
    Pose {
        part: "head",
        moved: [0.0, -0.5, 0.0],
        turned: [PI, 0.0, 0.0],
    },
    Pose {
        part: "body",
        moved: [0.0, -0.5, 0.0],
        turned: [PI, 0.0, 0.0],
    },
    Pose {
        part: "body/right_wing",
        moved: [0.0, 0.0, 1.0],
        turned: [0.0, -0.174_532_92, 0.0],
    },
    Pose {
        part: "body/left_wing",
        moved: [0.0, 0.0, 1.0],
        turned: [0.0, 0.174_532_92, 0.0],
    },
    turned("body/right_wing/right_wing_tip", [0.0, -2.094_395_2, 0.0]),
    turned("body/left_wing/left_wing_tip", [0.0, 2.094_395_2, 0.0]),
];

/// `GhastModel.setupAnim` at the start: 0.2 sin(i) + 0.4.
const TENTACLES: &[Pose] = &[
    turned("tentacle0", [0.4, 0.0, 0.0]),
    turned("tentacle1", [0.568_294, 0.0, 0.0]),
    turned("tentacle2", [0.581_859, 0.0, 0.0]),
    turned("tentacle3", [0.428_224, 0.0, 0.0]),
    turned("tentacle4", [0.248_64, 0.0, 0.0]),
    turned("tentacle5", [0.208_215, 0.0, 0.0]),
    turned("tentacle6", [0.344_117, 0.0, 0.0]),
    turned("tentacle7", [0.531_397, 0.0, 0.0]),
    turned("tentacle8", [0.597_872, 0.0, 0.0]),
];

const RED_MUSHROOM: &str = "minecraft:red_mushroom";

/// Two on the back and one on the head (`MushroomCowMushroomLayer`).
const MUSHROOMS: &[Worn] = &[
    Worn {
        block: RED_MUSHROOM,
        steps: &[([0.2, -0.35, 0.5], -48.0)],
        size: 1.0,
    },
    Worn {
        block: RED_MUSHROOM,
        steps: &[([0.2, -0.35, 0.5], 42.0), ([0.1, 0.0, -0.6], -48.0)],
        size: 1.0,
    },
    Worn {
        block: RED_MUSHROOM,
        steps: &[([0.0, 0.25, -0.5], 0.0), ([0.0, -0.7, -0.2], -78.0)],
        size: 1.0,
    },
];

/// `SnowGolemHeadLayer`: the head is 4 pixels below the model's origin.
const PUMPKIN: &[Worn] = &[Worn {
    block: "minecraft:carved_pumpkin",
    steps: &[([0.0, 0.25 - 0.343_75, 0.0], 0.0)],
    size: 0.625,
}];

#[rustfmt::skip]
pub fn mob(kind: Trophy) -> Mob {
    const fn plain(layers: &'static [Layer]) -> Mob {
        Mob { layers, ..PLAIN }
    }
    match kind {
        Trophy::Wolf => plain(const { &[layer("minecraft:wolf#main", "entity/wolf/wolf")] }),
        Trophy::Chicken => plain(const { &[layer("minecraft:chicken#main", "entity/chicken/chicken_temperate")] }),
        Trophy::Cow => plain(const { &[layer("minecraft:cow#main", "entity/cow/cow_temperate")] }),
        Trophy::Creeper => plain(const { &[layer("minecraft:creeper#main", "entity/creeper/creeper")] }),
        Trophy::Skeleton => Mob {
            poses: REACHING,
            ..plain(const { &[layer("minecraft:skeleton#main", "entity/skeleton/skeleton")] })
        },
        Trophy::PigZombie => Mob {
            poses: REACHING,
            ..plain(const { &[layer("minecraft:zombified_piglin#main", "entity/piglin/zombified_piglin")] })
        },
        // Today's model hangs lower than the original's, whose ears just clear the stand.
        Trophy::Bat => Mob {
            poses: RESTING,
            lift: 0.31,
            ..plain(const { &[layer("minecraft:bat#main", "entity/bat/bat")] })
        },
        Trophy::Zombie => Mob {
            poses: REACHING,
            ..plain(const { &[layer("minecraft:zombie#main", "entity/zombie/zombie")] })
        },
        Trophy::Witch => plain(const { &[layer("minecraft:witch#main", "entity/witch/witch")] }),
        // The original's farmer wore the brown robe, which is today's villager of the plains.
        Trophy::Villager => plain(const { &[
            layer("minecraft:villager#main", "entity/villager/villager"),
            layer("minecraft:villager#main", "entity/villager/type/plains"),
        ] }),
        // A tamed one, which its renderer makes smaller.
        Trophy::Ozelot => Mob {
            size: 0.8,
            ..plain(const { &[layer("minecraft:ocelot#main", "entity/cat/ocelot")] })
        },
        Trophy::Sheep => plain(const { &[
            layer("minecraft:sheep#main", "entity/sheep/sheep"),
            layer("minecraft:sheep#wool", "entity/sheep/sheep_wool"),
        ] }),
        Trophy::Blaze => plain(const { &[layer("minecraft:blaze#main", "entity/blaze/blaze")] }),
        Trophy::Silverfish => plain(const { &[layer("minecraft:silverfish#main", "entity/silverfish/silverfish")] }),
        Trophy::Spider => plain(const { &[
            layer("minecraft:spider#main", "entity/spider/spider"),
            eyes("minecraft:spider#main", "entity/spider/spider_eyes"),
        ] }),
        Trophy::CaveSpider => plain(const { &[
            layer("minecraft:cave_spider#main", "entity/spider/cave_spider"),
            eyes("minecraft:cave_spider#main", "entity/spider/spider_eyes"),
        ] }),
        Trophy::Slime => Mob {
            clear: Some(layer("minecraft:slime#outer", "entity/slime/slime")),
            ..plain(const { &[layer("minecraft:slime#main", "entity/slime/slime")] })
        },
        Trophy::Ghast => Mob {
            poses: TENTACLES,
            ..plain(const { &[layer("minecraft:ghast#main", "entity/ghast/ghast")] })
        },
        Trophy::Enderman => Mob {
            poses: HANGING,
            ..plain(const { &[
                layer("minecraft:enderman#main", "entity/enderman/enderman"),
                eyes("minecraft:enderman#main", "entity/enderman/enderman_eyes"),
            ] })
        },
        Trophy::LavaSlime => plain(const { &[layer("minecraft:magma_cube#main", "entity/slime/magmacube")] }),
        // `SquidRenderer` turns it about a point half a block up and sets it 1.2 lower.
        Trophy::Squid => Mob {
            lift: -0.7,
            ..plain(const { &[layer("minecraft:squid#main", "entity/squid/squid")] })
        },
        Trophy::MushroomCow => Mob {
            worn: MUSHROOMS,
            ..plain(const { &[layer("minecraft:mooshroom#main", "entity/cow/mooshroom_red")] })
        },
        Trophy::VillagerGolem => plain(const { &[layer("minecraft:iron_golem#main", "entity/iron_golem/iron_golem")] }),
        Trophy::SnowMan => Mob {
            worn: PUMPKIN,
            ..plain(const { &[layer("minecraft:snow_golem#main", "entity/snow_golem/snow_golem")] })
        },
        Trophy::Pig => plain(const { &[layer("minecraft:pig#main", "entity/pig/pig_temperate")] }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_its_own_mobs_model() {
        for kind in Trophy::all() {
            let first = mob(kind).layers[0];
            assert_eq!(first.model, format!("{}#main", kind.mob()));
            assert!(!first.glows);
        }
    }

    #[test]
    fn a_ghasts_tentacles_hang_as_at_its_first_moment() {
        for (i, tentacle) in TENTACLES.iter().enumerate() {
            let turn = 0.2 * (i as f32).sin() + 0.4;
            assert_eq!(tentacle.part, format!("tentacle{i}"));
            assert!((tentacle.turned[0] - turn).abs() < 1e-4);
        }
    }

    #[test]
    fn a_bat_hangs_just_above_its_stand() {
        // Its ears reach 7 pixels below the head's middle, which is at 16.5 of 24.
        let bat = mob(Trophy::Bat);
        let ears = (24.0 - 16.5 - 7.0) / 16.0 + bat.lift + Trophy::Bat.lift();
        assert!((0.0..0.05).contains(&ears), "{ears}");
    }
}
