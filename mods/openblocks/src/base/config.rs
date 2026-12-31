//! The settings of the whole mod: `config/openblocks-common.toml`, one row a key in the table at
//! `settings!` below.
//!
//! # Reading a setting
//!
//! ```
//! use openblocks::base::config::settings;
//! let push = settings().fan.fan_force;
//! ```
//!
//! In the hooks crate it is `ox::base::config::settings()`. The original's `category/name` is
//! `settings().category.name`, the name in snake case: `dropblock/searchDistance` is
//! `settings().dropblock.search_distance`. The value has its type and is within its limits
//! already; no caller checks it again.
//!
//! - Ask each time a value is needed, and never keep one in a static, a block entity or an item: a
//!   `Live` key changes while the game runs (the player saves the file, or a scenario's `settings`
//!   step does), and the next call gives the new value. Several values that belong together come
//!   from one `let settings = settings();`.
//! - Something made from a setting (a parsed list) is kept beside a copy of the setting it was made
//!   from, and made again when `settings()` gives another one.
//! - A `Restart` key keeps the value the game started with, as in the original, where only the keys
//!   marked `@OnLineModifiable` change in a running game. A `settings` step on one does nothing.
//!   A few keys without that mark are `Live` here all the same: `crane.doCraneCollisionCheck`,
//!   `features.explosiveEnchantGrief`, `features.flimFlamEnchantmentId`,
//!   `sponge.spongeStickUseCount`, `cursor.cursorMaxDistance`,
//!   `projector.lightUpWhenWorking`, `projector.renderHolographicCone`, `projector.brightness`,
//!   `projector.renderHolographicGrid` and `tomfoolery.weAreSeriousPeople`.
//! - Pure code takes the value as a parameter, so that its tests choose it; the hook reads it.
//! - In a test nothing is loaded, so `settings()` gives the defaults.
//!
//! The switches for single blocks and items, `blocks/<name>` and `items/<name>`, are
//! `settings().switches`, see [`super::switches`]. They are `Live`; recipes, loot and creative tabs follow
//! when the game reads them again.
//!
//! In a scenario the step is `{"settings": {"dropblock.searchDistance": 5}}`, the original's names.

use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use toml::{Table, Value};

use super::switches::{heading, Switches, SWITCHES};

/// The mod whose file this is.
pub const MOD_ID: &str = "openblocks";

/// `trophy/trophyDropChanceFormula`; `trophy_drop_result` is this formula.
pub const TROPHY_FORMULA: &str =
    "let([bias=rand()/4, selection=rand()], (looting + bias) * chance - selection)";

/// `features/lastStandFormula`; `last_stand_cost` is this formula.
pub const LAST_STAND_FORMULA: &str = "max(1, 50*(1-(hp-dmg))/ench)";

/// The farthest a cursor may be set to reach: more froze or crashed the original.
const CURSOR_LIMIT: i32 = 128;

/// When a changed file changes a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applies {
    /// As soon as the file is saved.
    Live,
    /// When the game is started again.
    Restart,
}

/// One key as the file has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub category: &'static str,
    pub name: &'static str,
    pub applies: Applies,
    /// As the file writes it.
    pub default: String,
    pub comment: &'static str,
}

/// Each row: when it applies, the field, the original's key, the type, the default, the limits a
/// value is cut to, the comment in the file.
macro_rules! settings {
    ($($category:ident: $Category:ident {
        $($applies:ident $field:ident $key:literal: $type:ty = $default:expr,
            $(within $limits:expr,)? $comment:literal;)*
    })*) => {
        /// Every setting, by category.
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct Settings {
            $(pub $category: $Category,)*
            pub switches: Switches,
        }

        $(
            #[derive(Clone, Debug, PartialEq)]
            pub struct $Category {
                $(#[doc = $comment] pub $field: $type,)*
            }

            impl Default for $Category {
                fn default() -> Self {
                    Self { $($field: $default,)* }
                }
            }
        )*

        /// Every key, in the order of the file.
        pub fn keys() -> Vec<Key> {
            let defaults = Settings::default();
            let mut keys = vec![$($(Key {
                category: stringify!($category),
                name: $key,
                applies: Applies::$applies,
                default: format!("{:?}", defaults.$category.$field),
                comment: $comment,
            },)*)*];
            keys.extend(SWITCHES.iter().map(|switch| Key {
                category: switch.category,
                name: switch.name,
                applies: Applies::Live,
                default: "true".to_owned(),
                comment: "",
            }));
            keys
        }

        impl Settings {
            /// The settings in `text`, and what was wrong with it. `running` holds the settings of
            /// a game that runs already: its `Restart` keys stay.
            fn read(text: &str, running: Option<&Self>) -> (Self, Vec<String>) {
                let mut settings = Self::default();
                let mut file = match Reader::new(text) {
                    Ok(file) => file,
                    // One slip while the game runs must not put every other key back.
                    Err(problem) => return (running.cloned().unwrap_or(settings), vec![problem]),
                };
                $($({
                    let name = concat!(stringify!($category), ".", $key);
                    let slot = &mut settings.$category.$field;
                    if let Some(value) = file.take::<$type>(stringify!($category), $key) {
                        *slot = value;
                    }
                    $(
                        let limits = $limits;
                        let cut = (*slot).clamp(*limits.start(), *limits.end());
                        if cut != *slot {
                            file.problems.push(format!("{name} = {slot:?} is cut to {cut:?}"));
                            *slot = cut;
                        }
                    )?
                    if let (Applies::Restart, Some(now)) = (Applies::$applies, running) {
                        let now = &now.$category.$field;
                        if slot != now {
                            file.problems.push(format!(
                                "{name} = {slot:?} counts when the game is started again"
                            ));
                            slot.clone_from(now);
                        }
                    }
                })*)*
                settings.switches =
                    Switches::read(|switch| file.take::<bool>(switch.category, switch.name));
                settings.keep_known_formulas(&mut file.problems);
                (settings, file.finish())
            }
        }
    };
}

// The limits of the sprinkler's range and of `xpToLiquidRatio` stop a crash of the original: a random
// number below nothing (TileEntitySprinkler line 68, which also overflows for a huge range) and a
// division by 0 (LiquidXpUtils line 10). A rate of 0, which crashes it too (lines 155 and 159), means
// never here.
// The two grave heights are 6 and 249 in the original, as far from the bottom and top of its world
// as these are from today's.
settings! {
    dropblock: Dropblock {
        Live search_distance "searchDistance": i32 = 20,
            "The range of the drop block";
        Live ignore_all_blocks "ignoreAllBlocks": bool = false,
            "Disable limit of blocks between elevators (equivalent to maxPassThrough = infinity)";
        Live ignore_half_blocks "ignoreHalfBlocks": bool = false,
            "The elevator will ignore half blocks when counting the blocks it can pass through";
        Live max_pass_through "maxPassThrough": i32 = 4,
            "The maximum amount of blocks the elevator can pass through before the teleport fails";
        Live center_on_block "centerOnBlock": bool = false,
            "Should elevator move player to center of block after teleporting";
        Live special_block_rules "specialBlockRules": Vec<String> = Vec::new(),
            "Defines blocks that are handled specially by elevators. Entries are in form <modId>:<blockName>:<action> or id:<blockId>:<action>. Possible actions: abort (elevator can't pass block), increment (counts for elevatorMaxBlockPassCount limit) and ignore";
        Live elevator_xp_drain_ratio "elevatorXpDrainRatio": f32 = 0.0,
            "XP consumed by elevator (total amount = ratio * distance)";
        Live irregular_blocks_are_passable "irregularBlocksArePassable": bool = true,
            "The elevator will try to pass through blocks that have custom collision boxes";
    }
    tanks: Tanks {
        Restart buckets_per_tank "bucketsPerTank": i32 = 16,
            "The amount of buckets each tank can hold";
        Live tank_ticks "tankTicks": bool = true,
            "Should tanks try to balance liquid amounts with neighbours";
        Live display_all_fluids "displayAllFluids": bool = true,
            "Should filled tanks be searchable with creative menu";
        Live fluid_difference_update_threshold "fluidDifferenceUpdateThreshold": i32 = 0,
            "Minimal difference in fluid level between neigbors required for tank update (can be used for performance finetuning";
        Live emit_light "emitLight": bool = true,
            "Tanks will emit light when they contain a liquid that glows (eg. lava)";
    }
    trophy: Trophy {
        Live trophy_drop_chance "trophyDropChance": f64 = 0.001,
            "Legacy value. For actual configuration, see 'trophyDropChanceFormula'";
        Live trophy_drop_chance_formula "trophyDropChanceFormula": String = TROPHY_FORMULA.to_owned(),
            "Formula for calculating trophy drop chance. Trophy drops when result is positive.\nOnly the default formula is known here; any other text is read as the default.";
    }
    sprinkler: Sprinkler {
        Live fertilize_chance "fertilizeChance": i32 = 500,
            "1/chance that crops will be fertilized without bonemeal";
        Live bonemeal_fertilize_chance "bonemealFertilizeChance": i32 = 200,
            "1/chance that crops will be fertilized with bonemeal";
        Live effective_range "effectiveRange": i32 = 4, within 0..=1024,
            "The range in each cardinal direction that crops will be affected.";
        Restart internal_tank_capacity "internalTankCapacity": i32 = 50,
            "Capacity (in mB) of internal tank.";
        Live bonemeal_consume_rate "bonemealConsumeRate": i32 = 600,
            "Consume rate of bonemeal (ticks/item).";
        Live water_consume_rate "waterConsumeRate": i32 = 20,
            "Consume rate of sprinkler (ticks/mB).";
    }
    glasses: Glasses {
        Live opacity "opacity": f64 = 0.95,
            "0.0 - no visible change to world, 1.0 - world fully obscured";
        Live use_texture "useTexture": bool = true,
            "Use texture for obscuring world";
    }
    imaginary: Imaginary {
        Live fading_speed "fadingSpeed": f32 = 0.0075,
            "Speed of imaginary blocks fading/appearing";
        Restart number_of_uses "numberOfUses": f32 = 10.0,
            "Number of newly created crayon/pencil uses";
    }
    crane: Crane {
        Live do_crane_collision_check "doCraneCollisionCheck": bool = false,
            "Enable collision checking of crane arm";
        Live boring_mode "boringMode": bool = true,
            "Use shift to control crane direction (otherwise, toggle every time)";
    }
    hacks: Hacks {
        Restart enable_experimental_features "enableExperimentalFeatures": bool = false,
            "Enable experimental features that may be buggy or broken entirely";
    }
    tomfoolery: Tomfoolery {
        Live we_are_serious_people "weAreSeriousPeople": bool = true,
            "Are you serious too?";
        Live do_it_while_typing "doItWhileTyping": bool = false,
            "You know, THAT thing! That you shouldn't do in public!";
        Live flim_flam_blacklist "flimFlamBlacklist": Vec<String> = Vec::new(),
            "Blacklist/Whitelist for effects used by flim-flam enchantment";
        Live reverse_blacklist "reverseBlacklist": bool = false,
            "If true, flim-flam blacklist will become whitelist";
        Live safe_only "safeOnly": bool = false,
            "Allow only flimflams that don't cause death (or at least very rarely)";
        Live silly_lore_display "sillyLoreDisplay": i32 = 1,
            "0 - lore hidden, 1 - visible only with pressed ALT, 2 - always visible";
    }
    debug: Debug {
        Live golden_eye_debug "goldenEyeDebug": bool = false,
            "Show structures found by golden eye";
        Live graves_debug "gravesDebug": bool = false,
            "Dump extra amount of data, every time grave is created";
    }
    graves: Graves {
        Live destructive_graves "destructiveGraves": bool = false,
            "Try to overwrite blocks with graves if no suitable place is found on first try";
        Live spawn_range "spawnRange": i32 = 10,
            "Size of cube searched for spaces suitable for grave spawning";
        Live store_contents "storeContents": bool = true,
            "Store contents of spawned graves into separate NBT files (can later be restored with ob_inventory command)";
        Live spawn_skeletons "spawnSkeletons": bool = true,
            "Should grave randomly spawn skeletons";
        Live skeleton_spawn_rate "skeletonSpawnRate": f64 = 0.002,
            "Spawn rate, range: 0..1, default: about 1 per 50s";
        Live requires_grave_in_inv "requiresGraveInInv": bool = false,
            "Require gravestone to be in a player's inventory (it is consumed)";
        Live special_action_frequency "specialActionFrequency": f64 = 0.03,
            "Frequency of special action on grave digging, 0..1";
        Live can_spawn_base "canSpawnBase": bool = true,
            "Can grave spawn single block of dirt when it has no block under?";
        Live minimal_pos_y "minimalPosY": i32 = -58,
            "Minimal height where grave should be spawned (default value selected to prevent spawning in bedrock)";
        Live maximal_pos_y "maximalPosY": i32 = 313,
            "Maximal height where grave should be spawned (default value selected to prevent spawning in bedrock)";
    }
    features: Features {
        Restart explosive_enchantment_id "explosiveEnchantmentId": i32 = 211,
            "Id of explosive enchantment Without effect here: an enchantment has a name instead.";
        Restart last_stand_enchantment_id "lastStandEnchantmentId": i32 = 212,
            "Id of last stand enchantment Without effect here: an enchantment has a name instead.";
        Live flim_flam_enchantment_id "flimFlamEnchantmentId": i32 = 213,
            "Id of flim flam enchantment An enchantment has a name instead: here this only turns bad luck, its pranks and the recipes of its books off, at 0 or below.";
        Live explosive_enchant_grief "explosiveEnchantGrief": bool = true,
            "Explosive enchant can break blocks at level 3";
        Live last_stand_formula "lastStandFormula": String = LAST_STAND_FORMULA.to_owned(),
            "Formula for XP cost (variables: hp,dmg,ench,xp). Note: calculation only triggers when hp - dmg < 1.\nOnly the default formula is known here; any other text is read as the default.";
        Live info_book "infoBook": bool = true,
            "Should every player get info book on first login";
        Restart xp_to_liquid_ratio "xpToLiquidRatio": i32 = 20, within 1..=i32::MAX,
            "Storage in mB needed to store single XP point";
    }
    cursor: Cursor {
        Live cursor_max_distance "cursorMaxDistance": i32 = 64, within 0..=CURSOR_LIMIT,
            "Maximum distance cursor can reach (warning: increasing may cause crashes)\nAt most 128.";
    }
    additional: Additional {
        Live disable_mob_names "disableMobNames": Vec<String> = Vec::new(),
            "List any mob names you want disabled on the server";
        Live dump_dead_players_inventories "dumpDeadPlayersInventories": bool = true,
            "Should player inventories be stored after death (can be later restored with ob_inventory command)";
    }
    cartographer: Cartographer {
        Live block_blacklist "blockBlacklist": Vec<String> = list(&["Natura:Cloud"]),
            "List of blocks that should be invisible to cartographer. Example: id:3,  OpenBlocks:openblocks_radio (case sensitive)";
        Live report_invalid_request "reportInvalidRequest": bool = false,
            "Should invalid height map request be always reported";
    }
    radio: Radio {
        Restart radio_villager_id "radioVillagerId": i32 = 6156,
            "Music merchant id (-1 to disable)\nAny number above 0 is the villager openblocks:radio.";
        Live radio_villager_sells_records "radioVillagerSellsRecords": bool = true,
            "Should tuned crystals sell records too";
    }
    fan: Fan {
        Live fan_force "fanForce": f64 = 0.05,
            "Maximum force applied every tick to entities nearby (linear decay)";
        Live fan_range "fanRange": f64 = 10.0,
            "Range of fan in blocks";
        Live is_redstone_activated "isRedstoneActivated": bool = true,
            "Is fan force controlled by redstone current";
    }
    sponge: Sponge {
        Live sponge_stick_use_count "spongeStickUseCount": i32 = 256,
            "SpongeOnAStick use count";
        Live sponge_range "spongeRange": i32 = 3,
            "Sponge block range (distance from center)";
        Live sponge_stick_range "spongeStickRange": i32 = 3,
            "Sponge on a stick range (distance from center)";
    }
    projector: Projector {
        Live light_up_when_working "lightUpWhenWorking": bool = true,
            "Projector will light up whenever it is displaying a map";
        Live render_holographic_cone "renderHolographicCone": bool = true,
            "Projector will render a holographic cone whenever active";
        Live brightness "brightness": i32 = -1,
            "The projector's cone will use the specified brightness value to render.\nValue must be between 0 and 255 inclusive. To use the default world brightness set -1 as the value.\nKeep in mind that default brightness means that the cone will render as light blue during the day and dark blue during the night.";
        Restart light_level "lightLevel": i32 = 10, within 0..=15,
            "Level of light emitted by the active projector. Defaults to 10. Must be at maximum 15 and positive";
        Live render_holographic_grid "renderHolographicGrid": bool = false,
            "The holographic cone will display a grid.\nThe grid texture may look a bit pixelated and there may be a little gap between two corners.\nThis is not an error and it is only a texture calculation problem (e.g. 0.25 does not correctly correspond to 16 pixels in a 64x64 texture)";
    }
    loot: Loot {
        Live donation_station "donationStation": bool = false,
            "Can donation stations be found in chests?";
        Live sonic_glasses "sonicGlasses": bool = false,
            "Can sonic glasses be found in chests?";
        Live technicolor_glasses "technicolorGlasses": bool = true,
            "Can technicolor glasses be found in chests?";
        Live stencil "stencil": bool = false,
            "Can stencils be found in chests?";
        Live paint_brush "paintBrush": bool = false,
            "Can paint brushes be found in chests?";
    }
    guide: Guide {
        Live redstone_sensitivity "redstoneSensitivity": i32 = 1,
            "How builder guide should react to redstone. 0 - not sensitive, 1 - powered == on, -1 - inverted";
        Live render_distance_sq "renderDistanceSq": f64 = 65536.0,
            "Square of guide maximum render distance";
        Restart use_advanced_renderer "useAdvancedRenderer": bool = true,
            "Try to use advanced OpenGL for performance improvement";
        Live max_half_axis "maxHalfAxis": i32 = 64, within 1..=128,
            "The most a guide reaches from its centre along one axis, 1 to 128.\nNot in the original, where a huge shape froze the game.";
    }
    scaffolding: Scaffolding {
        Live despawn_rate "despawnRate": i32 = 4,
            "The rate at which scaffolding should break. 0 - fastest";
    }
    egg: Egg {
        Live pick_blocks "pickBlocks": bool = true,
            "Can golden egg pick blocks while hatching (may lead to glitches)";
    }
    magnet: Magnet {
        Live pick_entities "pickEntities": bool = true,
            "Can crane magnet pick entities?";
        Live pick_blocks "pickBlocks": bool = true,
            "Can crane magnet pick block?";
    }
    ladder: Ladder {
        Live infinite_mode "infiniteMode": bool = false,
            "If true, ladders will behave in old way: single item will place ladder all the way down, but it will not drop when broken";
    }
    devnull: Devnull {
        Live sneak_click_to_gui "sneakClickToGui": bool = true,
            "If true, /dev/null will require sneaking in addition to clicking air to open gui";
    }
    hangglider: Hangglider {
        Live enable_thermal "enableThermal": bool = true,
            "Enable a whole new level of hanggliding experience through thermal lift. See keybindings for acoustic vario controls";
    }
    golden_eye: GoldenEye {
        Live structures "structures": Vec<String> = list(&[
            "#minecraft:village",
            "minecraft:stronghold",
            "#minecraft:mineshaft",
            "minecraft:desert_pyramid",
            "minecraft:jungle_pyramid",
            "minecraft:swamp_hut",
            "minecraft:fortress",
        ]),
            "Structures a golden eye looks for: names and #tags. Not in the original, which took every structure of the dimension.";
    }
}

impl Settings {
    fn keep_known_formulas(&mut self, problems: &mut Vec<String>) {
        for (name, text, known) in [
            (
                "trophy.trophyDropChanceFormula",
                &mut self.trophy.trophy_drop_chance_formula,
                TROPHY_FORMULA,
            ),
            (
                "features.lastStandFormula",
                &mut self.features.last_stand_formula,
                LAST_STAND_FORMULA,
            ),
        ] {
            if text != known {
                problems.push(format!(
                    "{name}: only the default formula is known, so it is used"
                ));
                known.clone_into(text);
            }
        }
    }
}

impl Dropblock {
    /// How many blocks an elevator looks along its column, in a world `world_height` blocks high:
    /// also with `ignoreAllBlocks` it never looks farther than the world is high.
    pub fn reach(&self, world_height: i32) -> i32 {
        self.search_distance.clamp(0, world_height.max(0))
    }
}

/// `trophyDropChanceFormula`: a trophy drops when this is above 0. `rolls` are its two random
/// numbers, each from 0 to below 1, in the order the formula draws them.
pub fn trophy_drop_result(looting: f64, chance: f64, rolls: [f64; 2]) -> f64 {
    let [bias, selection] = rolls;
    (looting + bias / 4.0) * chance - selection
}

/// `lastStandFormula`: the experience a hit of `damage` costs a player with `health` whose armour
/// has `level` levels of the enchantment, which is at least 1.
pub fn last_stand_cost(health: f64, damage: f64, level: f64) -> f64 {
    (50.0 * (1.0 - (health - damage)) / level).max(1.0)
}

fn list(entries: &[&str]) -> Vec<String> {
    entries.iter().map(|&entry| entry.to_owned()).collect()
}

static SETTINGS: LazyLock<RwLock<Arc<Settings>>> = LazyLock::new(RwLock::default);

/// The settings in force; see the head of this module.
pub fn settings() -> Arc<Settings> {
    SETTINGS
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The file as it is written when it is missing.
pub fn default_text() -> String {
    let mut text = String::from(
        "# OpenBlocks. A saved change counts within a second or two, except where a restart is named.\n\
         # A value that cannot be is read as its default.\n",
    );
    let mut category = "";
    for key in keys() {
        if key.category != category {
            category = key.category;
            text += "\n";
            for line in heading(category).lines() {
                text += &format!("# {line}\n");
            }
            text += &format!("[{category}]\n");
        }
        for line in key.comment.lines() {
            text += &format!("# {line}\n");
        }
        if key.applies == Applies::Restart {
            text += "# A change needs a restart of the game.\n";
        }
        text += &format!("{} = {}\n", key.name, key.default);
    }
    text
}

/// Takes every setting from the file read at the start of the game; returns what was wrong with
/// it, for the log.
pub fn load(text: &str) -> Vec<String> {
    take(text, false)
}

/// Takes the `Live` settings from the file saved while the game runs; returns what was wrong with
/// it, for the log.
pub fn reload(text: &str) -> Vec<String> {
    take(text, true)
}

fn take(text: &str, runs: bool) -> Vec<String> {
    let mut in_force = SETTINGS.write().unwrap_or_else(PoisonError::into_inner);
    let running = runs.then_some(&**in_force);
    let (settings, problems) = Settings::read(text, running);
    *in_force = Arc::new(settings);
    problems
}

/// A type a setting can have.
trait Kind: Sized {
    const NAME: &'static str;
    fn of(value: &Value) -> Option<Self>;
}

impl Kind for bool {
    const NAME: &'static str = "true or false";
    fn of(value: &Value) -> Option<Self> {
        value.as_bool()
    }
}

impl Kind for i32 {
    const NAME: &'static str = "a whole number";
    fn of(value: &Value) -> Option<Self> {
        value.as_integer()?.try_into().ok()
    }
}

impl Kind for f64 {
    const NAME: &'static str = "a number";
    fn of(value: &Value) -> Option<Self> {
        // `1` is a number too.
        value
            .as_float()
            .or_else(|| value.as_integer().map(|whole| whole as f64))
    }
}

impl Kind for f32 {
    const NAME: &'static str = "a number";
    fn of(value: &Value) -> Option<Self> {
        let value = f64::of(value)? as f32;
        value.is_finite().then_some(value)
    }
}

impl Kind for String {
    const NAME: &'static str = "a text in quotes";
    fn of(value: &Value) -> Option<Self> {
        value.as_str().map(str::to_owned)
    }
}

impl Kind for Vec<String> {
    const NAME: &'static str = "a list of texts";
    fn of(value: &Value) -> Option<Self> {
        value.as_array()?.iter().map(String::of).collect()
    }
}

/// The file's values nobody took yet, and what was wrong with those taken.
struct Reader {
    values: Table,
    problems: Vec<String>,
}

impl Reader {
    /// Err, with the problem, when the text is no TOML.
    fn new(text: &str) -> Result<Self, String> {
        let values = text.parse().map_err(|problem| {
            format!("the file cannot be read, nothing in it counts: {problem}")
        })?;
        Ok(Self {
            values,
            problems: Vec::new(),
        })
    }

    /// The value of a key; None, with a problem, when it is of another kind.
    fn take<T: Kind>(&mut self, category: &str, name: &str) -> Option<T> {
        let found = self
            .values
            .get_mut(category)?
            .as_table_mut()?
            .remove(name)?;
        let value = T::of(&found);
        if value.is_none() {
            self.problems.push(format!(
                "{category}.{name} = {found} is not {}; the default is used",
                T::NAME
            ));
        }
        value
    }

    /// Everything that was wrong, the names nobody took included.
    fn finish(mut self) -> Vec<String> {
        for (category, left) in &self.values {
            match left {
                Value::Table(names) => {
                    for name in names.keys() {
                        self.problems
                            .push(format!("there is no setting {category}.{name}"));
                    }
                }
                _ => self
                    .problems
                    .push(format!("there is no setting {category}")),
            }
        }
        self.problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// The outline's table: every key with its default, then the two keys only the port has.
    const TABLE: &[(&str, &str)] = &[
        ("dropblock.searchDistance", r#"20"#),
        ("dropblock.ignoreAllBlocks", r#"false"#),
        ("dropblock.ignoreHalfBlocks", r#"false"#),
        ("dropblock.maxPassThrough", r#"4"#),
        ("dropblock.centerOnBlock", r#"false"#),
        ("dropblock.specialBlockRules", r#"[]"#),
        ("dropblock.elevatorXpDrainRatio", r#"0.0"#),
        ("dropblock.irregularBlocksArePassable", r#"true"#),
        ("tanks.bucketsPerTank", r#"16"#),
        ("tanks.tankTicks", r#"true"#),
        ("tanks.displayAllFluids", r#"true"#),
        ("tanks.fluidDifferenceUpdateThreshold", r#"0"#),
        ("tanks.emitLight", r#"true"#),
        ("trophy.trophyDropChance", r#"0.001"#),
        (
            "trophy.trophyDropChanceFormula",
            r#""let([bias=rand()/4, selection=rand()], (looting + bias) * chance - selection)""#,
        ),
        ("sprinkler.fertilizeChance", r#"500"#),
        ("sprinkler.bonemealFertilizeChance", r#"200"#),
        ("sprinkler.effectiveRange", r#"4"#),
        ("sprinkler.internalTankCapacity", r#"50"#),
        ("sprinkler.bonemealConsumeRate", r#"600"#),
        ("sprinkler.waterConsumeRate", r#"20"#),
        ("glasses.opacity", r#"0.95"#),
        ("glasses.useTexture", r#"true"#),
        ("imaginary.fadingSpeed", r#"0.0075"#),
        ("imaginary.numberOfUses", r#"10.0"#),
        ("crane.doCraneCollisionCheck", r#"false"#),
        ("crane.boringMode", r#"true"#),
        ("hacks.enableExperimentalFeatures", r#"false"#),
        ("tomfoolery.weAreSeriousPeople", r#"true"#),
        ("tomfoolery.doItWhileTyping", r#"false"#),
        ("tomfoolery.flimFlamBlacklist", r#"[]"#),
        ("tomfoolery.reverseBlacklist", r#"false"#),
        ("tomfoolery.safeOnly", r#"false"#),
        ("tomfoolery.sillyLoreDisplay", r#"1"#),
        ("debug.goldenEyeDebug", r#"false"#),
        ("debug.gravesDebug", r#"false"#),
        ("graves.destructiveGraves", r#"false"#),
        ("graves.spawnRange", r#"10"#),
        ("graves.storeContents", r#"true"#),
        ("graves.spawnSkeletons", r#"true"#),
        ("graves.skeletonSpawnRate", r#"0.002"#),
        ("graves.requiresGraveInInv", r#"false"#),
        ("graves.specialActionFrequency", r#"0.03"#),
        ("graves.canSpawnBase", r#"true"#),
        ("graves.minimalPosY", r#"-58"#),
        ("graves.maximalPosY", r#"313"#),
        ("features.explosiveEnchantmentId", r#"211"#),
        ("features.lastStandEnchantmentId", r#"212"#),
        ("features.flimFlamEnchantmentId", r#"213"#),
        ("features.explosiveEnchantGrief", r#"true"#),
        (
            "features.lastStandFormula",
            r#""max(1, 50*(1-(hp-dmg))/ench)""#,
        ),
        ("features.infoBook", r#"true"#),
        ("features.xpToLiquidRatio", r#"20"#),
        ("cursor.cursorMaxDistance", r#"64"#),
        ("additional.disableMobNames", r#"[]"#),
        ("additional.dumpDeadPlayersInventories", r#"true"#),
        ("cartographer.blockBlacklist", r#"["Natura:Cloud"]"#),
        ("cartographer.reportInvalidRequest", r#"false"#),
        ("radio.radioVillagerId", r#"6156"#),
        ("radio.radioVillagerSellsRecords", r#"true"#),
        ("fan.fanForce", r#"0.05"#),
        ("fan.fanRange", r#"10.0"#),
        ("fan.isRedstoneActivated", r#"true"#),
        ("sponge.spongeStickUseCount", r#"256"#),
        ("sponge.spongeRange", r#"3"#),
        ("sponge.spongeStickRange", r#"3"#),
        ("projector.lightUpWhenWorking", r#"true"#),
        ("projector.renderHolographicCone", r#"true"#),
        ("projector.brightness", r#"-1"#),
        ("projector.lightLevel", r#"10"#),
        ("projector.renderHolographicGrid", r#"false"#),
        ("loot.donationStation", r#"false"#),
        ("loot.sonicGlasses", r#"false"#),
        ("loot.technicolorGlasses", r#"true"#),
        ("loot.stencil", r#"false"#),
        ("loot.paintBrush", r#"false"#),
        ("guide.redstoneSensitivity", r#"1"#),
        ("guide.renderDistanceSq", r#"65536.0"#),
        ("guide.useAdvancedRenderer", r#"true"#),
        ("scaffolding.despawnRate", r#"4"#),
        ("egg.pickBlocks", r#"true"#),
        ("magnet.pickEntities", r#"true"#),
        ("magnet.pickBlocks", r#"true"#),
        ("ladder.infiniteMode", r#"false"#),
        ("devnull.sneakClickToGui", r#"true"#),
        ("hangglider.enableThermal", r#"true"#),
        ("guide.maxHalfAxis", "64"),
        (
            "golden_eye.structures",
            r##"["#minecraft:village", "minecraft:stronghold", "#minecraft:mineshaft", "minecraft:desert_pyramid", "minecraft:jungle_pyramid", "minecraft:swamp_hut", "minecraft:fortress"]"##,
        ),
    ];

    fn read(text: &str) -> (Settings, Vec<String>) {
        Settings::read(text, None)
    }

    #[test]
    fn every_key_of_the_table_has_its_default() {
        assert_eq!(TABLE.len(), 86 + 2);
        let switches = SWITCHES.map(|one| (format!("{}.{}", one.category, one.name), "true"));
        let mut keys: BTreeMap<String, String> = keys()
            .into_iter()
            .map(|key| (format!("{}.{}", key.category, key.name), key.default))
            .collect();
        let table = TABLE
            .iter()
            .map(|(name, default)| (name.to_string(), *default));
        for (name, default) in table.chain(switches) {
            assert_eq!(keys.remove(&name).as_deref(), Some(default), "{name}");
        }
        assert!(keys.is_empty(), "not in the table: {keys:?}");
    }

    #[test]
    fn the_default_file_gives_the_defaults() {
        assert_eq!(read(&default_text()), (Settings::default(), vec![]));
        assert_eq!(read(""), (Settings::default(), vec![]));
        for key in keys() {
            let line = format!("{} = {}\n", key.name, key.default);
            assert!(default_text().contains(&line), "{line}");
        }
    }

    #[test]
    fn every_key_is_read_from_the_file() {
        for key in keys() {
            let changed = match key.default.as_str() {
                "true" => "false",
                "false" => "true",
                text if text.starts_with('[') => r#"["a"]"#,
                // Another formula is not known.
                text if text.starts_with('"') => continue,
                "1" => "2",
                _ => "1",
            };
            let (settings, problems) =
                read(&format!("[{}]\n{} = {changed}\n", key.category, key.name));
            assert_eq!(problems, [""; 0], "{}", key.name);
            assert_ne!(settings, Settings::default(), "{}", key.name);
        }
    }

    #[test]
    fn the_forms_of_toml_are_read() {
        let (settings, problems) = read(
            "\
[ dropblock ] # the elevator
searchDistance=7 # was 20
specialBlockRules = [
    \"a:b#c:abort\", # one
    'd:e:ignore',
]
[fan]
fanForce = 1
",
        );
        assert_eq!(problems, [""; 0]);
        assert_eq!(settings.dropblock.search_distance, 7);
        assert_eq!(
            settings.dropblock.special_block_rules,
            ["a:b#c:abort", "d:e:ignore"]
        );
        assert_eq!(settings.fan.fan_force, 1.0);
    }

    #[test]
    fn a_wrong_value_is_the_default_and_a_problem() {
        for line in [
            "searchDistance = many",
            "searchDistance = 1.5",
            "searchDistance = 99999999999",
            "searchDistance = \"5\"",
            "searchDistance =",
            "ignoreAllBlocks = 1",
            "specialBlockRules = [1]",
            "specialBlockRules = [\"a\"",
            "noSuchKey = 1",
            "searchDistance",
        ] {
            let (settings, problems) = read(&format!("[dropblock]\n{line}\n"));
            assert_eq!(settings, Settings::default(), "{line}");
            assert_eq!(problems.len(), 1, "{line}: {problems:?}");
        }
    }

    #[test]
    fn a_switch_is_on_unless_the_file_says_off() {
        let (settings, problems) = read("[blocks]\ngrave = false\n[items]\ncursor = false\n");
        assert_eq!(problems, [""; 0]);
        assert!(!settings.switches.has("openblocks:grave"));
        assert!(!settings.switches.has("openblocks:cursor"));
        assert!(settings.switches.has("openblocks:trophy"));
        for wrong in ["grave = 0", "grave = \"false\"", "noSuchBlock = false"] {
            let (settings, problems) = read(&format!("[blocks]\n{wrong}\n"));
            assert_eq!(settings, Settings::default(), "{wrong}");
            assert_eq!(problems.len(), 1, "{wrong}: {problems:?}");
        }
        // The original has no switch for it.
        let (settings, problems) = read("[items]\ngeneric = false\n");
        assert_eq!(settings, Settings::default());
        assert_eq!(problems, ["there is no setting items.generic"]);
    }

    #[test]
    fn values_are_cut_to_their_limits() {
        let (settings, problems) = read(
            "\
[cursor]
cursorMaxDistance = 200
[projector]
lightLevel = 16
[sprinkler]
effectiveRange = -1
bonemealConsumeRate = 0
waterConsumeRate = 0
[features]
xpToLiquidRatio = 0
[guide]
maxHalfAxis = 129
",
        );
        assert_eq!(problems.len(), 5, "{problems:?}");
        assert_eq!(settings.cursor.cursor_max_distance, 128);
        assert_eq!(settings.projector.light_level, 15);
        assert_eq!(settings.sprinkler.effective_range, 0);
        assert_eq!(settings.sprinkler.bonemeal_consume_rate, 0);
        assert_eq!(settings.sprinkler.water_consume_rate, 0);
        assert_eq!(settings.features.xp_to_liquid_ratio, 1);
        assert_eq!(settings.guide.max_half_axis, 128);
        assert_eq!(
            read("[projector]\nlightLevel = -1").0.projector.light_level,
            0
        );
    }

    #[test]
    fn an_elevator_looks_no_farther_than_the_world_is_high() {
        let mut elevator = Dropblock::default();
        assert_eq!(elevator.reach(384), 20);
        elevator.search_distance = i32::MAX;
        assert_eq!(elevator.reach(384), 384);
        elevator.search_distance = -1;
        assert_eq!(elevator.reach(384), 0);
    }

    #[test]
    fn another_formula_is_the_default_and_a_problem() {
        let (settings, problems) = read("[features]\nlastStandFormula = \"xp\"\n");
        assert_eq!(settings.features.last_stand_formula, LAST_STAND_FORMULA);
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn the_formulas() {
        assert_eq!(trophy_drop_result(3.0, 0.5, [0.0, 0.25]), 1.25);
        assert_eq!(trophy_drop_result(0.0, 1.0, [0.5, 0.0]), 0.125);
        assert!(trophy_drop_result(0.0, 0.001, [0.0, 0.0]) <= 0.0);
        assert_eq!(last_stand_cost(1.0, 5.0, 1.0), 250.0);
        assert_eq!(last_stand_cost(1.0, 5.0, 4.0), 62.5);
        assert_eq!(last_stand_cost(1.0, 0.01, 4.0), 1.0);
    }

    #[test]
    fn a_broken_file_changes_nothing_in_a_running_game() {
        let mut running = Settings::default();
        running.fan.fan_range = 3.0;
        let (settings, problems) = Settings::read("[fan]\nfanRange = \n", Some(&running));
        assert_eq!(settings, running);
        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn four_keys_are_live_that_the_original_reads_once() {
        let mut running = Settings::default();
        running.tanks.buckets_per_tank = 2;
        let (settings, problems) = Settings::read(
            "\
[tanks]
bucketsPerTank = 2
[crane]
doCraneCollisionCheck = true
[features]
explosiveEnchantGrief = false
[sponge]
spongeStickUseCount = 5
[cursor]
cursorMaxDistance = 7
",
            Some(&running),
        );
        assert_eq!(problems, [""; 0]);
        assert!(settings.crane.do_crane_collision_check);
        assert!(!settings.features.explosive_enchant_grief);
        assert_eq!(settings.sponge.sponge_stick_use_count, 5);
        assert_eq!(settings.cursor.cursor_max_distance, 7);
    }

    /// The only test that changes the settings in force, and it puts them back.
    #[test]
    fn a_running_game_follows_only_the_live_keys() {
        let text = "[fan]\nfanRange = 3\n[tanks]\nbucketsPerTank = 2\n";
        assert_eq!(load(text), [""; 0]);
        assert_eq!(settings().fan.fan_range, 3.0);
        assert_eq!(settings().tanks.buckets_per_tank, 2);
        let problems = reload("[fan]\nfanRange = 4\n[tanks]\nbucketsPerTank = 5\n");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(settings().fan.fan_range, 4.0);
        assert_eq!(settings().tanks.buckets_per_tank, 2);
        load("");
        assert_eq!(*settings(), Settings::default());
    }
}
