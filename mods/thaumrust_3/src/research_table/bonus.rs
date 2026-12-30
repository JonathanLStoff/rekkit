//! What the surroundings of a research table add to the aspects it offers: the place, the weather, living things and
//! blocks. The bonus of each offered aspect grows in steps, in the original's order; a step that would pass
//! [`CAP`] is left out.
//!
//! Where the original asks for a block's material, the rows name the blocks that had it, with their later kin.

use crate::aspects::aspect::Aspect;

pub const CAP: f32 = 5.0;
/// Blocks count this far from the table along each axis.
pub const BLOCK_REACH: i32 = 10;
/// Living things count this far from the table's sides.
pub const LIVING_REACH: f64 = 15.0;

const OURS: &str = "thaumrust_3:";

/// The bonuses of the offered aspects while they are added up.
pub struct Bonuses<'a> {
    aspects: &'a [Aspect],
    sums: Vec<f32>,
}

impl<'a> Bonuses<'a> {
    pub fn of(aspects: &'a [Aspect]) -> Self {
        Self {
            aspects,
            sums: vec![0.0; aspects.len()],
        }
    }

    pub fn add(&mut self, step: &Step) {
        for (aspect, sum) in self.aspects.iter().zip(&mut self.sums) {
            if step.aspects.contains(aspect) && *sum + step.amount <= CAP {
                *sum += step.amount;
            }
        }
    }

    pub fn add_all(&mut self, steps: impl IntoIterator<Item = Step>) {
        for step in steps {
            self.add(&step);
        }
    }

    /// In the order of the aspects.
    pub fn sums(self) -> Vec<f32> {
        self.sums
    }
}

/// An amount for each of some aspects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub amount: f32,
    pub aspects: &'static [Aspect],
}

const fn step(amount: f32, aspects: &'static [Aspect]) -> Step {
    Step { amount, aspects }
}

/// Where the table stands, and the hour and weather there.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub y: i32,
    pub day: bool,
    /// Light above the table at this hour, 0 to 15.
    pub light: i32,
    /// Whether the sky is seen from above the table.
    pub sky: bool,
    pub raining: bool,
    pub thundering: bool,
}

/// It is day while the sky is darkened by less than this.
const NIGHT_FROM: i32 = 4;

pub fn is_day(sky_darken: i32) -> bool {
    sky_darken < NIGHT_FROM
}

/// The original world's height; the winds blow at the same heights in a higher world.
const HEIGHT: f32 = 256.0;

pub fn place(at: Place) -> Vec<Step> {
    let y = at.y as f32;
    let dark = !at.day && at.light < 4 && !at.sky;
    let light = at.day && at.light > 11 && at.sky;
    let storm = &[Aspect::Weather, Aspect::Power, Aspect::Wind];
    holding([
        (dark, step(1.0, &[Aspect::Dark])),
        (light, step(1.0, &[Aspect::Light])),
        (y > HEIGHT * 0.5, step(1.0, &[Aspect::Wind])),
        (y > HEIGHT * 0.66, step(1.0, &[Aspect::Wind])),
        (y > HEIGHT * 0.75, step(1.0, &[Aspect::Wind])),
        (at.raining, step(1.0, &[Aspect::Weather])),
        (at.thundering, step(1.0, storm)),
    ])
}

fn holding<const N: usize>(steps: [(bool, Step); N]) -> Vec<Step> {
    let kept = steps.into_iter().filter(|(holds, _)| *holds);
    kept.map(|(_, step)| step).collect()
}

/// One living thing near the table.
#[derive(Clone, Copy, Debug, Default)]
pub struct Living<'a> {
    /// The id of its kind.
    pub kind: &'a str,
    pub airborne: bool,
    pub hurt: bool,
    /// Whether the game counts its kind as undead; ours are known here.
    pub undead: bool,
    pub poisoned: bool,
    pub regenerating: bool,
    pub resistant: bool,
    pub night_vision: bool,
    pub nauseous: bool,
}

const OUR_UNDEAD: &[&str] = &["thaumrust_3:angry_zombie", "thaumrust_3:giant_angry_zombie"];

/// The game's animals: those of the original's game and their later kin.
const ANIMALS: &[&str] = &[
    "minecraft:armadillo",
    "minecraft:axolotl",
    "minecraft:bee",
    "minecraft:camel",
    "minecraft:cat",
    "minecraft:chicken",
    "minecraft:cow",
    "minecraft:donkey",
    "minecraft:fox",
    "minecraft:frog",
    "minecraft:goat",
    "minecraft:happy_ghast",
    "minecraft:hoglin",
    "minecraft:horse",
    "minecraft:llama",
    "minecraft:mooshroom",
    "minecraft:mule",
    "minecraft:ocelot",
    "minecraft:panda",
    "minecraft:parrot",
    "minecraft:pig",
    "minecraft:polar_bear",
    "minecraft:rabbit",
    "minecraft:sheep",
    "minecraft:sniffer",
    "minecraft:strider",
    "minecraft:trader_llama",
    "minecraft:turtle",
    "minecraft:wolf",
];

pub fn living(it: Living) -> Vec<Step> {
    let undead = it.undead || OUR_UNDEAD.contains(&it.kind);
    let is = |name: &str| it.kind.strip_prefix("minecraft:") == Some(name);
    let spider = is("spider") || is("cave_spider");
    let golem = &[Aspect::Armor, Aspect::Weapon];
    let creeper = &[Aspect::Destruction, Aspect::Flux];
    holding([
        (it.airborne, step(0.5, &[Aspect::Flight])),
        (it.hurt, step(0.5, &[Aspect::Flesh])),
        (undead, step(0.3, &[Aspect::Death, Aspect::Evil])),
        (undead, step(0.2, &[Aspect::Spirit])),
        (it.poisoned, step(0.5, &[Aspect::Poison])),
        (it.regenerating, step(0.5, &[Aspect::Heal])),
        (it.resistant, step(0.5, &[Aspect::Armor])),
        (it.night_vision, step(0.5, &[Aspect::Vision])),
        (it.nauseous, step(0.5, &[Aspect::Flux])),
        (spider, step(0.3, &[Aspect::Insect])),
        (ANIMALS.contains(&it.kind), step(0.2, &[Aspect::Beast])),
        (is("sheep"), step(0.2, &[Aspect::Cloth])),
        (is("player"), step(0.4, &[Aspect::Control])),
        (is("villager"), step(0.3, &[Aspect::Control])),
        (is("villager"), step(0.5, &[Aspect::Exchange])),
        (is("iron_golem"), step(0.5, golem)),
        (is("blaze"), step(0.3, &[Aspect::Fire])),
        (is("creeper"), step(0.3, creeper)),
    ])
}

/// Some blocks and what each of them adds.
pub struct Row {
    /// Ids; one that starts with `#` is a tag, which never holds a block of ours here.
    pub blocks: &'static [&'static str],
    pub step: Step,
}

const fn row(amount: f32, aspects: &'static [Aspect], blocks: &'static [&'static str]) -> Row {
    Row {
        blocks,
        step: step(amount, aspects),
    }
}

/// A block counts for the first row it is in.
pub const BLOCKS: &[Row] = {
    use Aspect::*;
    &[
        row(0.5, &[Sound], &["minecraft:jukebox"]),
        row(1.0, &[Control, Light], &["minecraft:beacon"]),
        row(
            0.5,
            &[Knowledge, Evil],
            &[
                "minecraft:skeleton_skull",
                "minecraft:skeleton_wall_skull",
                "minecraft:wither_skeleton_skull",
                "minecraft:wither_skeleton_wall_skull",
                "minecraft:zombie_head",
                "minecraft:zombie_wall_head",
                "minecraft:player_head",
                "minecraft:player_wall_head",
                "minecraft:creeper_head",
                "minecraft:creeper_wall_head",
                "minecraft:dragon_head",
                "minecraft:dragon_wall_head",
                "minecraft:piglin_head",
                "minecraft:piglin_wall_head",
            ],
        ),
        row(
            0.5,
            &[Craft, Tool],
            &[
                "minecraft:anvil",
                "minecraft:chipped_anvil",
                "minecraft:damaged_anvil",
            ],
        ),
        row(1.0, &[Crystal, Valuable], &["minecraft:diamond_block"]),
        row(0.1, &[Vision], &["minecraft:glass_pane"]),
        row(0.1, &[Crystal], &["minecraft:glass"]),
        // The original's two rows, rose and dandelion, add the same.
        row(0.2, &[Flower], &["#minecraft:small_flowers"]),
        row(0.1, &[Wood], &["#minecraft:logs"]),
        row(0.2, &[Craft, Tool], &["minecraft:crafting_table"]),
        row(
            0.2,
            &[Trap],
            &[
                "minecraft:stone_pressure_plate",
                "#minecraft:wooden_pressure_plates",
            ],
        ),
        row(0.5, &[Knowledge, Evil], &["thaumrust_3:brain_in_a_jar"]),
        row(0.33, &[Trap], &["thaumrust_3:warded_jar"]),
        row(0.75, &[Metal], &["minecraft:iron_block"]),
        row(0.75, &[Valuable], &["minecraft:gold_block"]),
        row(
            0.2,
            &[Fungus],
            &[
                "minecraft:brown_mushroom_block",
                "minecraft:red_mushroom_block",
                "minecraft:mushroom_stem",
                "minecraft:brown_mushroom",
                "minecraft:red_mushroom",
            ],
        ),
        row(0.5, &[Knowledge], &["minecraft:bookshelf"]),
        row(1.0, &[Beast, Craft, Trap], &["minecraft:spawner"]),
        row(0.5, &[Void], &["minecraft:chest"]),
        row(0.2, &[Crop], &["minecraft:farmland"]),
        row(0.5, &[Eldritch], &["minecraft:end_portal_frame"]),
        row(1.0, &[Void], &["minecraft:ender_chest"]),
        row(0.2, &[Fire, Rock], &["minecraft:lava"]),
        row(0.5, &[Fire], &["minecraft:fire", "minecraft:soul_fire"]),
        row(0.1, &[Dark, Rock, Earth], &["minecraft:bedrock"]),
        row(0.5, &[Death], &["minecraft:dead_bush"]),
        row(1.0, &[Magic], &["minecraft:enchanting_table"]),
        row(0.2, &[Water], &["minecraft:water"]),
        row(0.15, &[Power, Mechanism], &["minecraft:redstone_wire"]),
        row(0.25, &[Power, Mechanism], &["minecraft:repeater"]),
        row(
            0.5,
            &[Eldritch, Void],
            &[
                "minecraft:nether_portal",
                "minecraft:end_portal",
                "minecraft:end_gateway",
            ],
        ),
        row(
            0.25,
            &[Life],
            &["minecraft:cake", "#minecraft:candle_cakes"],
        ),
        row(0.2, &[Insect], &["minecraft:cobweb"]),
        row(0.25, &[Destruction, Fire], &["minecraft:tnt"]),
        row(0.3, &[Mechanism, Motion], &["minecraft:piston"]),
        row(1.0, &[Magic], &["minecraft:emerald_block"]),
        row(2.0, &[Eldritch, Evil, Magic], &["minecraft:dragon_egg"]),
        row(0.2, &[Cold], &["minecraft:ice", "minecraft:frosted_ice"]),
        // Not short grass, ferns and vines: they had a material of their own.
        row(
            0.2,
            &[Plant],
            &[
                "#minecraft:saplings",
                "#minecraft:crops",
                "minecraft:attached_melon_stem",
                "minecraft:attached_pumpkin_stem",
                "minecraft:sugar_cane",
                "minecraft:lily_pad",
                "minecraft:nether_wart",
                "minecraft:cocoa",
                "minecraft:sweet_berry_bush",
                "minecraft:sunflower",
                "minecraft:lilac",
                "minecraft:rose_bush",
                "minecraft:peony",
                "minecraft:tall_grass",
                "minecraft:large_fern",
                "thaumrust_3:greatwood_sapling",
                "thaumrust_3:silverwood_sapling",
                "thaumrust_3:cinderpearl",
                "thaumrust_3:shimmerleaf",
            ],
        ),
        row(0.25, &[Light], &["minecraft:redstone_lamp"]),
        row(0.5, &[Magic], &["minecraft:brewing_stand"]),
        row(
            0.5,
            &[Water],
            &[
                "minecraft:cauldron",
                "minecraft:water_cauldron",
                "minecraft:lava_cauldron",
                "minecraft:powder_snow_cauldron",
            ],
        ),
        row(0.15, &[Pure], &["thaumrust_3:silverwood_log"]),
    ]
};

/// What one block adds. `in_tag` says whether it is in a tag.
pub fn block(id: &str, in_tag: impl Fn(&str) -> bool) -> Option<Step> {
    let is = |entry: &&str| match entry.strip_prefix('#') {
        Some(tag) => !id.starts_with(OURS) && in_tag(tag),
        None => *entry == id,
    };
    let row = BLOCKS.iter().find(|row| row.blocks.iter().any(is))?;
    Some(row.step)
}

#[cfg(test)]
mod tests {
    use super::Aspect::*;
    use super::*;

    const NOON: Place = Place {
        y: 64,
        day: true,
        light: 15,
        sky: true,
        raining: false,
        thundering: false,
    };

    fn total(aspects: &[Aspect], steps: impl IntoIterator<Item = Step>) -> Vec<f32> {
        let mut bonuses = Bonuses::of(aspects);
        bonuses.add_all(steps);
        bonuses.sums()
    }

    fn plain(id: &str) -> Option<Step> {
        block(id, |_| false)
    }

    fn tagged(id: &str, tag: &str) -> Option<Step> {
        block(id, |asked| asked == tag)
    }

    #[test]
    fn a_step_past_the_cap_is_left_out() {
        let iron = plain("minecraft:iron_block").unwrap();
        // 6 x 0.75 = 4.5; a seventh would make 5.25.
        assert_eq!(total(&[Metal], [iron; 6]), [4.5]);
        assert_eq!(total(&[Metal], [iron; 60]), [4.5]);
        let books = plain("minecraft:bookshelf").unwrap();
        assert_eq!(total(&[Knowledge], [books; 10]), [5.0]);
        assert_eq!(total(&[Knowledge], [books; 11]), [5.0]);
    }

    #[test]
    fn a_smaller_step_still_fits_after_one_that_did_not() {
        let large = [step(0.75, &[Metal]); 7];
        let steps = large.into_iter().chain([step(0.5, &[Metal])]);
        assert_eq!(total(&[Metal], steps), [5.0]);
    }

    #[test]
    fn only_offered_aspects_grow_in_their_order() {
        let beacon = plain("minecraft:beacon").unwrap();
        assert_eq!(total(&[Light, Metal, Control], [beacon]), [1.0, 0.0, 1.0]);
        assert!(total(&[], [beacon]).is_empty());
    }

    #[test]
    fn light_and_dark() {
        let of = |at| total(&[Dark, Light], place(at));
        assert_eq!(of(NOON), [0.0, 1.0]);
        assert_eq!(of(Place { light: 11, ..NOON }), [0.0, 0.0]);
        assert_eq!(of(Place { sky: false, ..NOON }), [0.0, 0.0]);
        let cave = Place {
            day: false,
            light: 3,
            sky: false,
            ..NOON
        };
        assert_eq!(of(cave), [1.0, 0.0]);
        assert_eq!(of(Place { light: 4, ..cave }), [0.0, 0.0]);
        assert_eq!(of(Place { sky: true, ..cave }), [0.0, 0.0]);
        assert_eq!(of(Place { day: true, ..cave }), [0.0, 0.0]);
        assert!(is_day(3) && !is_day(4));
    }

    #[test]
    fn wind_by_height() {
        let wind = |y| total(&[Wind], place(Place { y, ..NOON }))[0];
        let heights = [-60, 128, 129, 168, 169, 192, 193, 300];
        assert_eq!(heights.map(wind), [0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0]);
    }

    #[test]
    fn weather() {
        let of = |at| total(&[Weather, Power, Wind], place(at));
        let rain = Place {
            raining: true,
            ..NOON
        };
        assert_eq!(of(rain), [1.0, 0.0, 0.0]);
        let storm = Place {
            thundering: true,
            ..rain
        };
        assert_eq!(of(storm), [2.0, 1.0, 1.0]);
    }

    #[test]
    fn what_creatures_are() {
        let of = |kind| {
            living(Living {
                kind,
                ..Living::default()
            })
        };
        let animal = step(0.2, &[Beast]);
        assert_eq!(of("minecraft:cow"), [animal]);
        assert_eq!(of("minecraft:sheep"), [animal, step(0.2, &[Cloth])]);
        assert_eq!(of("minecraft:spider"), [step(0.3, &[Insect])]);
        assert_eq!(of("minecraft:cave_spider"), [step(0.3, &[Insect])]);
        assert_eq!(of("minecraft:player"), [step(0.4, &[Control])]);
        let villager = [step(0.3, &[Control]), step(0.5, &[Exchange])];
        assert_eq!(of("minecraft:villager"), villager);
        assert_eq!(of("minecraft:iron_golem"), [step(0.5, &[Armor, Weapon])]);
        assert_eq!(of("minecraft:blaze"), [step(0.3, &[Fire])]);
        assert_eq!(of("minecraft:creeper"), [step(0.3, &[Destruction, Flux])]);
        let undead = [step(0.3, &[Death, Evil]), step(0.2, &[Spirit])];
        assert_eq!(of("thaumrust_3:angry_zombie"), undead);
        assert!(of("minecraft:squid").is_empty());
        assert!(of("other:sheep").is_empty());
    }

    #[test]
    fn how_creatures_are() {
        let all = Living {
            kind: "minecraft:zombie",
            airborne: true,
            hurt: true,
            undead: true,
            poisoned: true,
            regenerating: true,
            resistant: true,
            night_vision: true,
            nauseous: true,
        };
        let aspects = [
            Flight, Flesh, Death, Evil, Spirit, Poison, Heal, Armor, Vision, Flux,
        ];
        let sums = total(&aspects, living(all));
        assert_eq!(sums, [0.5, 0.5, 0.3, 0.3, 0.2, 0.5, 0.5, 0.5, 0.5, 0.5]);
        let hurt = Living {
            kind: "minecraft:pig",
            hurt: true,
            ..Living::default()
        };
        let pigs = |n| total(&[Flesh], (0..n).flat_map(|_| living(hurt)));
        assert_eq!(pigs(8), [4.0]);
        assert_eq!(pigs(20), [5.0]);
    }

    /// The original's list from top to bottom, with one block of each row.
    #[test]
    fn the_whole_table_in_its_order() {
        let expected: &[(&str, f32, &[Aspect])] = &[
            ("jukebox", 0.5, &[Sound]),
            ("beacon", 1.0, &[Control, Light]),
            ("creeper_wall_head", 0.5, &[Knowledge, Evil]),
            ("damaged_anvil", 0.5, &[Craft, Tool]),
            ("diamond_block", 1.0, &[Crystal, Valuable]),
            ("glass_pane", 0.1, &[Vision]),
            ("glass", 0.1, &[Crystal]),
            ("#small_flowers", 0.2, &[Flower]),
            ("#logs", 0.1, &[Wood]),
            ("crafting_table", 0.2, &[Craft, Tool]),
            ("stone_pressure_plate", 0.2, &[Trap]),
            ("brain_in_a_jar", 0.5, &[Knowledge, Evil]),
            ("warded_jar", 0.33, &[Trap]),
            ("iron_block", 0.75, &[Metal]),
            ("gold_block", 0.75, &[Valuable]),
            ("red_mushroom", 0.2, &[Fungus]),
            ("bookshelf", 0.5, &[Knowledge]),
            ("spawner", 1.0, &[Beast, Craft, Trap]),
            ("chest", 0.5, &[Void]),
            ("farmland", 0.2, &[Crop]),
            ("end_portal_frame", 0.5, &[Eldritch]),
            ("ender_chest", 1.0, &[Void]),
            ("lava", 0.2, &[Fire, Rock]),
            ("fire", 0.5, &[Fire]),
            ("bedrock", 0.1, &[Dark, Rock, Earth]),
            ("dead_bush", 0.5, &[Death]),
            ("enchanting_table", 1.0, &[Magic]),
            ("water", 0.2, &[Water]),
            ("redstone_wire", 0.15, &[Power, Mechanism]),
            ("repeater", 0.25, &[Power, Mechanism]),
            ("nether_portal", 0.5, &[Eldritch, Void]),
            ("cake", 0.25, &[Life]),
            ("cobweb", 0.2, &[Insect]),
            ("tnt", 0.25, &[Destruction, Fire]),
            ("piston", 0.3, &[Mechanism, Motion]),
            ("emerald_block", 1.0, &[Magic]),
            ("dragon_egg", 2.0, &[Eldritch, Evil, Magic]),
            ("ice", 0.2, &[Cold]),
            ("lily_pad", 0.2, &[Plant]),
            ("redstone_lamp", 0.25, &[Light]),
            ("brewing_stand", 0.5, &[Magic]),
            ("cauldron", 0.5, &[Water]),
            ("silverwood_log", 0.15, &[Pure]),
        ];
        assert_eq!(BLOCKS.len(), expected.len());
        for (row, &(name, amount, aspects)) in BLOCKS.iter().zip(expected) {
            let named = |entry: &&str| {
                let path = entry.split_once(':').map(|(_, path)| path);
                path == Some(name.trim_start_matches('#'))
                    && entry.starts_with('#') == name.starts_with('#')
            };
            assert!(row.blocks.iter().any(named), "{name}");
            assert_eq!((row.step.amount, row.step.aspects), (amount, aspects));
        }
    }

    #[test]
    fn tags_and_what_is_not_in_the_table() {
        const LOGS: &str = "minecraft:logs";
        let birch = tagged("minecraft:birch_log", LOGS);
        assert_eq!(birch, Some(step(0.1, &[Wood])));
        // To the game ours are logs too; to the table silverwood is pure and greatwood nothing.
        let silverwood = tagged("thaumrust_3:silverwood_log", LOGS);
        assert_eq!(silverwood, Some(step(0.15, &[Pure])));
        assert_eq!(tagged("thaumrust_3:greatwood_log", LOGS), None);
        for id in [
            "minecraft:air",
            "minecraft:sticky_piston",
            "minecraft:trapped_chest",
            "minecraft:short_grass",
            "minecraft:vine",
        ] {
            assert_eq!(plain(id), None, "{id}");
        }
    }
}
