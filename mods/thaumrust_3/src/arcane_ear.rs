//! The arcane ear (`TileSensor`): its note, the instrument it listens for, and its redstone count.

pub const BLOCK: &str = "thaumrust_3:arcane_ear";
/// Notes of a note block; the click after the last starts again at 0.
pub const NOTES: u8 = 25;
/// How long it gives redstone after its note, in ticks.
pub const SIGNAL_TICKS: i32 = 10;
/// Its redstone, on every side.
pub const POWER: i32 = 15;
/// How loud it plays.
pub const VOLUME: f32 = 3.0;
/// 64 blocks, squared.
const RANGE_SQUARED: i64 = 4096;

/// The instruments a block below can give, by the name of the note block's property. The saved tone is the
/// place in this list; the original's five come first, in its order.
pub const INSTRUMENTS: [&str; 20] = [
    "harp",
    "basedrum",
    "snare",
    "hat",
    "bass",
    "flute",
    "bell",
    "guitar",
    "chime",
    "xylophone",
    "iron_xylophone",
    "cow_bell",
    "didgeridoo",
    "bit",
    "banjo",
    "pling",
    "trumpet",
    "trumpet_exposed",
    "trumpet_oxidized",
    "trumpet_weathered",
];

/// The tone of an instrument; none for a mob head's, which no block below gives.
pub fn tone_of(instrument: &str) -> Option<u8> {
    let at = INSTRUMENTS.iter().position(|name| *name == instrument)?;
    u8::try_from(at).ok()
}

/// The sound of a tone, as a note block plays it.
pub fn sound(tone: u8) -> String {
    let name = INSTRUMENTS.get(usize::from(tone)).unwrap_or(&"harp");
    format!("minecraft:block.note_block.{name}")
}

pub fn pitch(note: u8) -> f32 {
    ((f32::from(note) - 12.0) / 12.0).exp2()
}

/// What the block entity keeps. The redstone count is not part of it: it is not saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ear {
    pub note: u8,
    pub tone: u8,
}

impl Ear {
    /// A right-click.
    pub fn raise(&mut self) {
        self.note = (self.note + 1) % NOTES;
    }

    /// Whether the ear at `pos` answers to `played`.
    pub fn hears(self, pos: [i32; 3], played: &Played) -> bool {
        let near = |i: usize| i64::from(pos[i]) - i64::from(played.pos[i]);
        // Farther than the range on one axis is too far, and cannot overflow the sum.
        let within = (0..3).all(|i| near(i).abs() <= 64);
        within
            && (0..3).map(|i| near(i).pow(2)).sum::<i64>() <= RANGE_SQUARED
            && played.tone == self.tone
            && played.note == self.note
    }
}

/// A note block that played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Played {
    pub pos: [i32; 3],
    pub tone: u8,
    pub note: u8,
}

/// The redstone count after one more tick.
pub fn count(left: i32, heard: bool) -> i32 {
    if heard {
        SIGNAL_TICKS
    } else {
        (left - 1).max(0)
    }
}

/// The tone that `block` gives a note block above it. The engine tells no mod a block's instrument, so this
/// follows the game's tags, and names where they do not say it.
pub fn tone_below(block: &str, in_tag: impl Fn(&str) -> bool) -> u8 {
    tone_of(instrument_below(block, in_tag)).unwrap_or(0)
}

const WOOD_TAGS: [&str; 13] = [
    "minecraft:planks",
    "minecraft:logs",
    "minecraft:bamboo_blocks",
    "minecraft:wooden_stairs",
    "minecraft:wooden_slabs",
    "minecraft:wooden_fences",
    "minecraft:fence_gates",
    "minecraft:wooden_doors",
    "minecraft:wooden_trapdoors",
    "minecraft:wooden_pressure_plates",
    "minecraft:all_signs",
    "minecraft:banners",
    "minecraft:beehives",
];

/// Blocks for the pickaxe that are a harp all the same, by the end of their names.
const NOT_STONE: [&str; 32] = [
    "rail",
    "iron_door",
    "iron_trapdoor",
    "anvil",
    "bell",
    "lantern",
    "chain",
    "bars",
    "cauldron",
    "hopper",
    "brewing_stand",
    "ice",
    "shulker_box",
    "amethyst_block",
    "budding_amethyst",
    "amethyst_bud",
    "amethyst_cluster",
    "diamond_block",
    "netherite_block",
    "lapis_block",
    "redstone_block",
    "weighted_pressure_plate",
    "button",
    "piston",
    "grindstone",
    "lightning_rod",
    "piston_head",
    "ancient_debris",
    "chiseled_soulshale",
    "crafter",
    "lodestone",
    "packed_mud",
];

fn instrument_below(block: &str, in_tag: impl Fn(&str) -> bool) -> &'static str {
    let Some(name) = block.strip_prefix("minecraft:") else {
        return by_tool(in_tag);
    };
    match name {
        "clay" => return "flute",
        "gold_block" => return "bell",
        "brittle_ice" | "chiseled_packed_ice" | "ice_crystal" | "icicle" => return "chime",
        "bone_block" => return "xylophone",
        "iron_block" => return "iron_xylophone",
        "soul_sand" => return "cow_bell",
        "pumpkin" => return "didgeridoo",
        "emerald_block" => return "bit",
        "hay_block" => return "banjo",
        "glowstone" => return "pling",
        "bedrock"
        | "end_portal_frame"
        | "reinforced_deepslate"
        | "creaking_heart"
        | "resin_block"
        | "trial_spawner"
        | "vault" => return "basedrum",
        "sea_lantern" | "beacon" | "conduit" => return "hat",
        "sand" | "red_sand" | "gravel" | "suspicious_sand" | "suspicious_gravel" | "heavy_core" => {
            return "snare";
        }
        "chest"
        | "trapped_chest"
        | "crafting_table"
        | "bookshelf"
        | "chiseled_bookshelf"
        | "jukebox"
        | "note_block"
        | "daylight_detector"
        | "lectern"
        | "loom"
        | "barrel"
        | "composter"
        | "cartography_table"
        | "fletching_table"
        | "smithing_table"
        | "campfire"
        | "soul_campfire"
        | "brown_mushroom_block"
        | "red_mushroom_block"
        | "mushroom_stem"
        | "mangrove_roots" => return "bass",
        _ => {}
    }
    if let Some(trumpet) = trumpet(name) {
        return trumpet;
    }
    // The block itself, its bricks and what is made of them.
    if name.starts_with("packed_ice") {
        return "chime";
    }
    // Stone with silverfish in it is no stone.
    if name.starts_with("infested_") {
        return "harp";
    }
    if name.starts_with("bamboo_mosaic") || name.ends_with("_shelf") {
        return "bass";
    }
    if name.ends_with("glass") || name.ends_with("glass_pane") {
        return "hat";
    }
    if name.ends_with("concrete_powder") {
        return "snare";
    }
    if in_tag("minecraft:wool") || name.ends_with("_wool_slab") || name.ends_with("_wool_stairs") {
        return "guitar";
    }
    if WOOD_TAGS.iter().any(|tag| in_tag(tag)) {
        return "bass";
    }
    let copper = name.contains("copper") && !name.ends_with("_ore") && name != "raw_copper_block";
    let stone = in_tag("minecraft:mineable/pickaxe")
        && !copper
        && !NOT_STONE.iter().any(|end| name.ends_with(end));
    if stone { "basedrum" } else { "harp" }
}

/// Full copper and what is cut from it, by its age; not its bars, bulbs, doors and the like.
fn trumpet(name: &str) -> Option<&'static str> {
    let name = name.strip_prefix("waxed_").unwrap_or(name);
    let ages = [
        ("exposed_", "trumpet_exposed"),
        ("weathered_", "trumpet_weathered"),
        ("oxidized_", "trumpet_oxidized"),
    ];
    let aged = ages
        .iter()
        .find_map(|(age, trumpet)| Some((name.strip_prefix(age)?, *trumpet)));
    let (shape, trumpet) = aged.unwrap_or((name, "trumpet"));
    let copper = matches!(
        shape,
        "copper"
            | "copper_block"
            | "chiseled_copper"
            | "cut_copper"
            | "cut_copper_slab"
            | "cut_copper_stairs"
    );
    copper.then_some(trumpet)
}

/// Another mod's block, by its tool as the original went by material.
fn by_tool(in_tag: impl Fn(&str) -> bool) -> &'static str {
    if in_tag("minecraft:mineable/pickaxe") {
        "basedrum"
    } else if in_tag("minecraft:mineable/axe") {
        "bass"
    } else {
        "harp"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICKAXE: [&str; 1] = ["minecraft:mineable/pickaxe"];

    fn below(block: &str, tags: &[&str]) -> &'static str {
        INSTRUMENTS[usize::from(tone_below(block, |tag| tags.contains(&tag)))]
    }

    #[test]
    fn the_25th_click_brings_the_first_note_back() {
        let mut ear = Ear::default();
        for note in 1..NOTES {
            ear.raise();
            assert_eq!(ear.note, note);
        }
        ear.raise();
        assert_eq!(ear.note, 0);
    }

    #[test]
    fn hears_its_note_and_instrument_up_to_64_blocks() {
        let ear = Ear { note: 3, tone: 1 };
        let at = |pos, tone, note| ear.hears([0, 0, 0], &Played { pos, tone, note });
        assert!(at([0, 64, 0], 1, 3));
        assert!(at([-64, 0, 0], 1, 3));
        assert!(!at([0, 65, 0], 1, 3));
        assert!(!at([64, 1, 0], 1, 3));
        assert!(!at([1, 0, 0], 1, 4));
        assert!(!at([1, 0, 0], 0, 3));
        assert!(!at([i32::MAX, i32::MIN, 0], 1, 3));
    }

    #[test]
    fn the_signal_lasts_10_ticks_and_starts_anew() {
        let mut left = count(0, true);
        let mut on = 0;
        while left > 0 {
            on += 1;
            left = count(left, false);
        }
        assert_eq!(on, 10);
        assert_eq!(count(4, true), SIGNAL_TICKS);
        assert_eq!(count(0, false), 0);
    }

    #[test]
    fn the_pitch_is_the_note_blocks() {
        assert!((pitch(0) - 0.5).abs() < 1e-6);
        assert!((pitch(12) - 1.0).abs() < 1e-6);
        assert!((pitch(24) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn the_five_instruments_of_the_original_keep_their_numbers() {
        assert_eq!(tone_below("minecraft:dirt", |_| false), 0);
        assert_eq!(tone_below("minecraft:stone", |t| PICKAXE.contains(&t)), 1);
        assert_eq!(tone_below("minecraft:sand", |_| false), 2);
        assert_eq!(tone_below("minecraft:glass", |_| false), 3);
        let planks = |tag: &str| tag == "minecraft:planks";
        assert_eq!(tone_below("minecraft:oak_planks", planks), 4);
    }

    #[test]
    fn the_newer_instruments_and_the_metals() {
        assert_eq!(below("minecraft:gold_block", &PICKAXE), "bell");
        assert_eq!(below("minecraft:red_wool", &["minecraft:wool"]), "guitar");
        assert_eq!(below("minecraft:packed_ice", &PICKAXE), "chime");
        assert_eq!(below("minecraft:blue_ice", &PICKAXE), "harp");
        assert_eq!(below("minecraft:diamond_block", &PICKAXE), "harp");
        assert_eq!(below("minecraft:copper_ore", &PICKAXE), "basedrum");
        assert_eq!(below("minecraft:copper_bulb", &PICKAXE), "harp");
        let waxed = below("minecraft:waxed_exposed_copper", &PICKAXE);
        assert_eq!(waxed, "trumpet_exposed");
        assert_eq!(below("other:marble", &PICKAXE), "basedrum");
        assert_eq!(below("other:crate", &["minecraft:mineable/axe"]), "bass");
        assert_eq!(below("minecraft:air", &[]), "harp");
    }

    /// Each as in the game's own data (26.4.1) for the note block, where neither the tool nor a tag says it.
    #[test]
    fn the_instruments_are_the_games_own() {
        for (instrument, names) in [
            (
                "harp",
                "lodestone ancient_debris packed_mud crafter chiseled_soulshale piston_head infested_stone \
                 infested_deepslate infested_chiseled_stone_bricks copper_bars waxed_exposed_copper_bulb \
                 weathered_copper_door oxidized_lightning_rod iron_door blue_ice netherite_block",
            ),
            (
                "basedrum",
                "stone creaking_heart reinforced_deepslate resin_block trial_spawner vault bedrock \
                 raw_copper_block copper_ore",
            ),
            ("snare", "heavy_core gravel white_concrete_powder"),
            (
                "bass",
                "oak_shelf warped_shelf chiseled_bookshelf bamboo_mosaic bamboo_mosaic_slab \
                 bamboo_mosaic_stairs",
            ),
            ("guitar", "red_wool_slab light_blue_wool_stairs"),
            (
                "chime",
                "packed_ice chiseled_packed_ice brittle_ice ice_crystal icicle packed_ice_bricks \
                 packed_ice_brick_slab packed_ice_brick_stairs packed_ice_brick_wall",
            ),
            (
                "trumpet",
                "copper_block chiseled_copper cut_copper waxed_cut_copper_slab",
            ),
            (
                "trumpet_exposed",
                "exposed_copper exposed_cut_copper waxed_exposed_chiseled_copper",
            ),
            (
                "trumpet_weathered",
                "weathered_copper weathered_cut_copper_stairs waxed_weathered_copper",
            ),
            (
                "trumpet_oxidized",
                "oxidized_copper oxidized_chiseled_copper waxed_oxidized_cut_copper_slab",
            ),
        ] {
            for name in names.split_whitespace() {
                let block = format!("minecraft:{name}");
                assert_eq!(below(&block, &PICKAXE), instrument, "{name}");
            }
        }
    }

    #[test]
    fn sounds_by_name_and_no_tone_for_a_head() {
        assert_eq!(sound(1), "minecraft:block.note_block.basedrum");
        assert_eq!(sound(200), "minecraft:block.note_block.harp");
        assert_eq!(tone_of("zombie"), None);
    }
}
