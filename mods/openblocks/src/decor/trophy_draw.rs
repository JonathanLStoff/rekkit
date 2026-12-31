use std::f32::consts::{FRAC_PI_2, PI};

use super::trophy_kinds::Trophy;

pub const STAND: f32 = 0.2;
pub const GROUND: f32 = 1.501;

#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub model: &'static str,
    pub sprite: &'static str,
    pub glows: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub part: &'static str,
    pub moved: [f32; 3],
    pub turned: [f32; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct Worn {
    pub block: &'static str,
    pub steps: &'static [([f32; 3], f32)],
    pub size: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Mob {
    pub layers: &'static [Layer],
    pub clear: Option<Layer>,
    pub poses: &'static [Pose],
    pub worn: &'static [Worn],
    pub lift: f32,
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

const REACHING: &[Pose] = &[
    turned("right_arm", [-FRAC_PI_2, -0.1, 0.1]),
    turned("left_arm", [-FRAC_PI_2, 0.1, -0.1]),
];

const HANGING: &[Pose] = &[
    turned("right_arm", [0.0, 0.0, 0.1]),
    turned("left_arm", [0.0, 0.0, -0.1]),
];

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

const fn segment(part: &'static str, x: f32, turn: f32) -> Pose {
    Pose {
        part,
        moved: [x, 0.0, 0.0],
        turned: [0.0, turn, 0.0],
    }
}

const WRIGGLING: &[Pose] = &[
    segment("segment0", 0.0, 0.471_239),
    segment("segment1", 0.285_25, 0.279_918),
    segment("segment2", 0.0, 0.092_329),
    segment("segment3", 0.620_583, 0.049_145),
    segment("segment4", 1.195_133, -0.145_62),
    segment("segment5", 1.332_865, -0.444_288),
    segment("segment6", 0.776_645, -0.746_958),
    segment("layer0", 0.0, 0.092_329),
    segment("layer1", 1.195_133, -0.145_62),
    segment("layer2", 0.285_25, 0.279_918),
];

const TAIL: &[Pose] = &[turned("tail2", [1.727_876_1, 0.0, 0.0])];

const TWIGS: &[Pose] = &[
    Pose {
        part: "left_arm",
        moved: [0.0, 0.0, -1.0],
        turned: [0.0, 0.0, 1.0],
    },
    Pose {
        part: "right_arm",
        moved: [0.0, 0.0, 1.0],
        turned: [0.0, PI, -1.0],
    },
];

const RED_MUSHROOM: &str = "minecraft:red_mushroom";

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
        Trophy::Wolf => plain(const { &[layer("minecraft:wolf#main", "openblocks:mob/wolf")] }),
        Trophy::Chicken => plain(const { &[layer("minecraft:chicken#main", "openblocks:mob/chicken_temperate")] }),
        Trophy::Cow => plain(const { &[layer("minecraft:cow#main", "openblocks:mob/cow_temperate")] }),
        Trophy::Creeper => plain(const { &[layer("minecraft:creeper#main", "openblocks:mob/creeper")] }),
        Trophy::Skeleton => Mob {
            poses: REACHING,
            ..plain(const { &[layer("minecraft:skeleton#main", "openblocks:mob/skeleton")] })
        },
        Trophy::PigZombie => Mob {
            poses: REACHING,
            ..plain(const { &[layer("minecraft:zombified_piglin#main", "openblocks:mob/zombified_piglin")] })
        },
        Trophy::Bat => Mob {
            poses: RESTING,
            lift: 0.31,
            ..plain(const { &[layer("minecraft:bat#main", "openblocks:mob/bat")] })
        },
        Trophy::Zombie => Mob {
            poses: REACHING,
            ..plain(const { &[layer("minecraft:zombie#main", "openblocks:mob/zombie")] })
        },
        Trophy::Witch => plain(const { &[layer("minecraft:witch#main", "openblocks:mob/witch")] }),
        Trophy::Villager => plain(const { &[
            layer("minecraft:villager#main", "openblocks:mob/villager"),
            layer("minecraft:villager#main", "openblocks:mob/villager_plains"),
        ] }),
        Trophy::Ozelot => Mob {
            size: 0.8,
            poses: TAIL,
            ..plain(const { &[layer("minecraft:ocelot#main", "openblocks:mob/ocelot")] })
        },
        Trophy::Sheep => plain(const { &[
            layer("minecraft:sheep#main", "openblocks:mob/sheep"),
            layer("minecraft:sheep#wool", "openblocks:mob/sheep_wool"),
        ] }),
        Trophy::Blaze => plain(const { &[layer("minecraft:blaze#main", "openblocks:mob/blaze")] }),
        Trophy::Silverfish => Mob {
            poses: WRIGGLING,
            ..plain(const { &[layer("minecraft:silverfish#main", "openblocks:mob/silverfish")] })
        },
        Trophy::Spider => plain(const { &[
            layer("minecraft:spider#main", "openblocks:mob/spider"),
            eyes("minecraft:spider#main", "entity/spider/spider_eyes"),
        ] }),
        Trophy::CaveSpider => plain(const { &[
            layer("minecraft:cave_spider#main", "openblocks:mob/cave_spider"),
            eyes("minecraft:cave_spider#main", "entity/spider/spider_eyes"),
        ] }),
        Trophy::Slime => Mob {
            clear: Some(layer("minecraft:slime#outer", "openblocks:mob/slime")),
            ..plain(const { &[layer("minecraft:slime#main", "openblocks:mob/slime")] })
        },
        Trophy::Ghast => Mob {
            poses: TENTACLES,
            ..plain(const { &[layer("minecraft:ghast#main", "openblocks:mob/ghast")] })
        },
        Trophy::Enderman => Mob {
            poses: HANGING,
            ..plain(const { &[
                layer("minecraft:enderman#main", "openblocks:mob/enderman"),
                eyes("minecraft:enderman#main", "entity/enderman/enderman_eyes"),
            ] })
        },
        Trophy::LavaSlime => plain(const { &[layer("minecraft:magma_cube#main", "openblocks:mob/magmacube")] }),
        Trophy::Squid => Mob {
            lift: -0.7,
            ..plain(const { &[layer("minecraft:squid#main", "openblocks:mob/squid")] })
        },
        Trophy::MushroomCow => Mob {
            worn: MUSHROOMS,
            ..plain(const { &[layer("minecraft:mooshroom#main", "openblocks:mob/mooshroom_red")] })
        },
        Trophy::VillagerGolem => plain(const { &[layer("minecraft:iron_golem#main", "openblocks:mob/iron_golem")] }),
        Trophy::SnowMan => Mob {
            worn: PUMPKIN,
            poses: TWIGS,
            ..plain(const { &[layer("minecraft:snow_golem#main", "openblocks:mob/snow_golem")] })
        },
        Trophy::Pig => plain(const { &[layer("minecraft:pig#main", "openblocks:mob/pig_temperate")] }),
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
    fn every_texture_in_the_atlas_has_a_name_of_ours() {
        let atlas = include_str!("../../content/assets/minecraft/atlases/blocks.json");
        for line in atlas
            .lines()
            .filter(|line| line.contains("minecraft:entity/"))
        {
            assert!(line.contains(r#""sprite": "openblocks:mob/"#), "{line}");
        }
        let there = |sprite: &str| atlas.contains(&format!(r#""sprite": "{sprite}""#));
        for kind in Trophy::all() {
            let mob = mob(kind);
            for layer in mob.layers.iter().chain(&mob.clear) {
                assert!(layer.glows || there(layer.sprite), "{}", layer.sprite);
            }
        }
        assert!(there(crate::luggage::render::CHARGE));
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
    fn a_silverfish_is_bent_as_at_its_first_moment() {
        let bent = |i: usize| {
            let away = (i as f32 - 2.0).abs();
            let (sin, cos) = (0.15 * PI * i as f32).sin_cos();
            [sin * PI * 0.2 * away, cos * PI * 0.05 * (1.0 + away)]
        };
        let segments = (0..7).map(|i| (format!("segment{i}"), i));
        let layers = [2, 4, 1].into_iter().zip(0..);
        let layers = layers.map(|(on, i)| (format!("layer{i}"), on));
        let all: Vec<_> = segments.chain(layers).collect();
        assert_eq!(all.len(), WRIGGLING.len());
        for (pose, (part, i)) in WRIGGLING.iter().zip(all) {
            let [moved, turned] = bent(i);
            assert_eq!(pose.part, part);
            assert!((pose.moved[0] - moved).abs() < 1e-4, "{part} {moved}");
            assert!((pose.turned[1] - turned).abs() < 1e-4, "{part} {turned}");
        }
    }

    #[test]
    fn a_bat_hangs_just_above_its_stand() {
        let bat = mob(Trophy::Bat);
        let ears = (24.0 - 16.5 - 7.0) / 16.0 + bat.lift + Trophy::Bat.lift();
        assert!((0.0..0.05).contains(&ears), "{ears}");
    }
}
