//! The config file (`Config#initialize`): its sections, names, comments and defaults, read into one [`Config`].
//!
//! The text keeps Forge's layout (`B:allow_cheat_sheet=false` in `general { }`). The aura backup options and the numeric
//! block, item, entity and enchantment ids of the original have no use here and are not written.

use Setting::{Bool, Int, Text};

/// The file's name in the game's `config/` folder.
pub const FILE: &str = "thaumrust_3.cfg";

/// Every option, as read once at start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// One node per this many chunks on average. Not checked: a value under 1 is the reader's to refuse.
    pub node_rarity: i32,
    /// One node in this many is special. Not checked, as `node_rarity`.
    pub special_node_rarity: i32,
    /// Aspects show without shift, and shift hides them.
    pub display_aspects: bool,
    /// A Thaumonomicon used in creative mode teaches all research.
    pub allow_cheat_sheet: bool,
    /// Warded blocks are hardened; off, they are only decoration.
    pub allow_warded_stone: bool,
    /// Golems play the chest's animation and sound.
    pub golem_chest_interact: bool,
    /// Full names (`minecraft:iron_door`) of the blocks a portable hole stops at, besides the built-in ones.
    pub portable_hole_blacklist: Vec<String>,
    /// Marks generated chunks; another key generates the enabled features again.
    pub regen_key: String,
    pub regen_aura_nodes: bool,
    /// Drop the saved auras this run. True for one run only: the file goes back to false.
    pub remove_aura_nodes: bool,
    pub regen_structures: bool,
    pub regen_cinnibar_ore: bool,
    pub regen_amber_ore: bool,
    pub regen_infused_stone: bool,
    pub regen_trees: bool,
    /// Research chances, in percent.
    pub base_exp_chance: i32,
    pub base_safe_chance: i32,
    pub base_safe_loss: i32,
    pub base_thorough_chance: i32,
    pub base_thorough_loss: i32,
    pub spawn_angry_zombies: bool,
    pub spawn_fire_bats: bool,
}

impl Config {
    /// Whether the creature may spawn by nature (`Config#initEntitySpawns`). The switches leave its spawners, eggs
    /// and flux events alone.
    pub fn spawns_naturally(&self, creature: &str) -> bool {
        match creature {
            "thaumrust_3:angry_zombie" => self.spawn_angry_zombies,
            "thaumrust_3:firebat" => self.spawn_fire_bats,
            _ => true,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        load("").0
    }
}

/// Reads the file's text (empty when there is no file). Returns the values and the text the file should now hold: missing
/// options are added, bad values are back at their defaults and `remove_aura_nodes` is false.
pub fn load(text: &str) -> (Config, String) {
    let entries = parse(text);
    let values = Values(
        OPTIONS
            .iter()
            .map(|option| (option, option.resolve(&entries)))
            .collect(),
    );
    (values.config(), values.to_text(&entries))
}

/// An option's default, which also sets its type.
#[derive(Clone, Copy)]
enum Setting {
    Int(i32),
    Bool(bool),
    Text(&'static str),
}

impl Setting {
    /// The type letter before the key.
    fn letter(self) -> &'static str {
        match self {
            Int(_) => "I",
            Bool(_) => "B",
            Text(_) => "S",
        }
    }
}

struct Opt {
    section: &'static str,
    key: &'static str,
    default: Setting,
    comment: &'static str,
}

impl Opt {
    /// The file's value, or the default where it is missing or not of the option's type.
    fn resolve(&self, entries: &[Entry]) -> String {
        let found = entries
            .iter()
            .rfind(|entry| self.is(entry))
            .map(|entry| entry.value.as_str());
        match self.default {
            Int(default) => found
                .and_then(|value| value.parse().ok())
                .unwrap_or(default)
                .to_string(),
            Bool(default) => found
                .and_then(|value| value.to_ascii_lowercase().parse().ok())
                .unwrap_or(default)
                .to_string(),
            Text(default) => found.unwrap_or(default).to_owned(),
        }
    }

    fn is(&self, entry: &Entry) -> bool {
        entry.key == self.key && entry.section.eq_ignore_ascii_case(self.section)
    }
}

/// One `letter:key=value` line of a file.
struct Entry {
    section: String,
    letter: String,
    key: String,
    value: String,
}

fn parse(text: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut section = String::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_suffix('{') {
            section = name.trim().trim_matches('"').to_owned();
        } else if line == "}" {
            section.clear();
        } else if let Some((name, value)) = line.split_once('=') {
            if let (Some((letter, key)), false) = (name.split_once(':'), section.is_empty()) {
                entries.push(Entry {
                    section: section.clone(),
                    letter: letter.trim().to_owned(),
                    key: key.trim().trim_matches('"').to_owned(),
                    value: value.trim().to_owned(),
                });
            }
        }
    }
    entries
}

/// Every option with its value as text.
struct Values(Vec<(&'static Opt, String)>);

impl Values {
    fn text(&self, key: &str) -> &str {
        self.0
            .iter()
            .find(|(option, _)| option.key == key)
            .map_or("", |(_, value)| value)
    }

    fn int(&self, key: &str) -> i32 {
        self.text(key).parse().unwrap_or_default()
    }

    fn flag(&self, key: &str) -> bool {
        self.text(key) == "true"
    }

    fn config(&self) -> Config {
        Config {
            node_rarity: self.int("node_rarity"),
            special_node_rarity: self.int("special_node_rarity"),
            display_aspects: self.flag("display_aspects"),
            allow_cheat_sheet: self.flag("allow_cheat_sheet"),
            allow_warded_stone: self.flag("allow_warded_stone"),
            golem_chest_interact: self.flag("golem_chest_interact"),
            portable_hole_blacklist: block_names(self.text("portablehole_blacklist")),
            regen_key: self.text("regen_key").to_owned(),
            regen_aura_nodes: self.flag("aura_nodes"),
            remove_aura_nodes: self.flag(REMOVE_AURA),
            regen_structures: self.flag("structures"),
            regen_cinnibar_ore: self.flag("cinnibar_ore"),
            regen_amber_ore: self.flag("amber_ore"),
            regen_infused_stone: self.flag("infused_stone"),
            regen_trees: self.flag("trees"),
            base_exp_chance: self.int("base_exp_chance"),
            base_safe_chance: self.int("base_safe_chance"),
            base_safe_loss: self.int("base_safe_loss"),
            base_thorough_chance: self.int("base_thorough_chance"),
            base_thorough_loss: self.int("base_thorough_loss"),
            spawn_angry_zombies: self.flag("spawn_angry_zombies"),
            spawn_fire_bats: self.flag("spawn_fire_bats"),
        }
    }

    /// The whole file. Entries of `read` that are no option of ours stay in it, as Forge keeps them.
    fn to_text(&self, read: &[Entry]) -> String {
        let unknown: Vec<&Entry> = read
            .iter()
            .filter(|entry| !OPTIONS.iter().any(|option| option.is(entry)))
            .collect();
        let mut sections: Vec<(&str, &str)> = SECTIONS.to_vec();
        for entry in &unknown {
            if !sections
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(&entry.section))
            {
                sections.push((&entry.section, ""));
            }
        }

        let rule = "#".repeat(20);
        let mut out = String::from("# Configuration file\n");
        for (name, comment) in sections {
            out += &format!("\n{rule}\n# {name}\n");
            if !comment.is_empty() {
                out += &format!("#{}\n# {comment}\n", "=".repeat(19));
            }
            out += &format!("{rule}\n\n{name} {{\n");
            for (option, value) in self.0.iter().filter(|(option, _)| option.section == name) {
                let value = if option.key == REMOVE_AURA {
                    "false"
                } else {
                    value
                };
                if !option.comment.is_empty() {
                    out += &format!("    # {}\n", option.comment);
                }
                out += &format!("    {}:{}={value}\n", option.default.letter(), option.key);
            }
            for entry in &unknown {
                if entry.section.eq_ignore_ascii_case(name) {
                    out += &format!("    {}:\"{}\"={}\n", entry.letter, entry.key, entry.value);
                }
            }
            out += "}\n";
        }
        out
    }
}

/// The block names of a comma-delimited list. A name without a namespace is Minecraft's; what is no name (a numeric id of
/// the original too) is skipped, as the original skips what is no number.
fn block_names(list: &str) -> Vec<String> {
    list.split(',')
        .filter_map(|name| {
            let name = name.trim();
            let (space, path) = name.split_once(':').unwrap_or(("minecraft", name));
            let valid = |part: &str, extra: &str| {
                !part.is_empty()
                    && part
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || extra.contains(c))
            };
            let number = name.chars().all(|c| c.is_ascii_digit());
            (!number && valid(space, "_.-") && valid(path, "_.-/"))
                .then(|| format!("{space}:{path}"))
        })
        .collect()
}

const GENERAL: &str = "general";
const REGEN: &str = "World_Regeneration";
const RESEARCH: &str = "Research";
const SPAWNING: &str = "Monster_Spawning";
const REMOVE_AURA: &str = "remove_aura_nodes";

/// The sections and their comments.
const SECTIONS: [(&str, &str); 4] = [
    (GENERAL, ""),
    (
        REGEN,
        "If a chunk is encountered that skipped TC worldgen, then the game will attempt to regenerate certain world features if they are set to true. CAUTION: Best used for worlds created before you added this mod, and only if you know what you are doing. Backups are advised.",
    ),
    (RESEARCH, "Various research related things."),
    (SPAWNING, "Will these mobs spawn"),
];

const fn opt(
    section: &'static str,
    key: &'static str,
    default: Setting,
    comment: &'static str,
) -> Opt {
    Opt {
        section,
        key,
        default,
        comment,
    }
}

static OPTIONS: [Opt; 22] = [
    opt(
        GENERAL,
        "node_rarity",
        Int(23),
        "How rare nodes are in the world. The number means there will be (on average) one node per N chunks. Nodes are genned with a minimum distance of 64 blocks between them so setting the number to 1 will probably not result in 1 node per chunk.",
    ),
    opt(
        GENERAL,
        "special_node_rarity",
        Int(75),
        "The chance of a node being special (pure, dark, unstable, etc.). The number means roughly 1 in N nodes will be special, so setting the number to 5 will mean 1 in 5 nodes may be special.",
    ),
    opt(
        GENERAL,
        "display_aspects",
        Bool(false),
        "Item aspects are hidden by default and pressing shift reveals them. Changing this setting to 'true' will reverse this behaviour and always display aspects unless shift is pressed.",
    ),
    opt(
        GENERAL,
        "allow_cheat_sheet",
        Bool(false),
        "Enables a version of the Thauminomicon in creative mode that grants you all the research when you first use it.",
    ),
    opt(
        GENERAL,
        "allow_warded_stone",
        Bool(true),
        "If set to false, warded stone, doors and glass will just be cosmetic in nature and not have its hardened properties (everyone will be able to break it with equal ease).",
    ),
    opt(
        GENERAL,
        "golem_chest_interact",
        Bool(true),
        "If set to true golems will attempt to play the chest opening animations and sounds whenever they interact with them.",
    ),
    opt(
        GENERAL,
        "portablehole_blacklist",
        Text("minecraft:iron_door"),
        "This is a comma-delimited list of any block-id's the portable hole is not allowed to pass through.",
    ),
    opt(
        REGEN,
        "regen_key",
        Text("DEFAULT"),
        "This key is used to keep track of which chunk have been generated/regenerated. Changing it will cause the regeneration code to run again, so only change it if you want it to happen. Useful to regen only one world feature at a time.",
    ),
    opt(REGEN, "aura_nodes", Bool(false), ""),
    opt(
        REGEN,
        REMOVE_AURA,
        Bool(false),
        "Do not load auras in chunks the next time the game/server is run. This will have the effect of deleting the aura in that chunk. This setting will automatically be set back to false. USE WITH CAUTION... obviously",
    ),
    opt(REGEN, "structures", Bool(false), ""),
    opt(REGEN, "cinnibar_ore", Bool(false), ""),
    opt(REGEN, "amber_ore", Bool(false), ""),
    opt(REGEN, "infused_stone", Bool(false), ""),
    opt(REGEN, "trees", Bool(false), ""),
    opt(
        RESEARCH,
        "base_exp_chance",
        Int(33),
        "The base % chance of success for experimental research",
    ),
    opt(
        RESEARCH,
        "base_safe_chance",
        Int(15),
        "The base % chance of success for 'safe' research",
    ),
    opt(
        RESEARCH,
        "base_safe_loss",
        Int(25),
        "The base % chance of item loss for 'safe' research",
    ),
    opt(
        RESEARCH,
        "base_thorough_chance",
        Int(55),
        "The base % chance of success for 'thorough' research",
    ),
    opt(
        RESEARCH,
        "base_thorough_loss",
        Int(75),
        "The base % chance of item loss for 'thorough' research",
    ),
    opt(SPAWNING, "spawn_angry_zombies", Bool(true), ""),
    opt(SPAWNING, "spawn_fire_bats", Bool(true), ""),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_originals() {
        let expected = Config {
            node_rarity: 23,
            special_node_rarity: 75,
            display_aspects: false,
            allow_cheat_sheet: false,
            allow_warded_stone: true,
            golem_chest_interact: true,
            portable_hole_blacklist: vec!["minecraft:iron_door".into()],
            regen_key: "DEFAULT".into(),
            regen_aura_nodes: false,
            remove_aura_nodes: false,
            regen_structures: false,
            regen_cinnibar_ore: false,
            regen_amber_ore: false,
            regen_infused_stone: false,
            regen_trees: false,
            base_exp_chance: 33,
            base_safe_chance: 15,
            base_safe_loss: 25,
            base_thorough_chance: 55,
            base_thorough_loss: 75,
            spawn_angry_zombies: true,
            spawn_fire_bats: true,
        };
        assert_eq!(Config::default(), expected);
    }

    #[test]
    fn the_written_file_reads_back_unchanged() {
        let (config, text) = load("");
        assert_eq!(load(&text), (config, text.clone()));
        for part in [
            "\ngeneral {\n",
            "\nWorld_Regeneration {\n",
            "\nResearch {\n",
            "\nMonster_Spawning {\n",
            "    # The base % chance of success for experimental research\n    I:base_exp_chance=33\n",
            "    B:allow_warded_stone=true\n",
            "    S:portablehole_blacklist=minecraft:iron_door\n",
        ] {
            assert!(text.contains(part), "{part}");
        }
        assert!(!text.contains("backup_"));
    }

    #[test]
    fn every_option_is_read_from_the_file() {
        let (defaults, text) = load("");
        for option in &OPTIONS {
            let (old, new) = match option.default {
                Int(value) => (value.to_string(), "7".to_owned()),
                Bool(value) => (value.to_string(), (!value).to_string()),
                Text(value) => (value.to_owned(), "other".to_owned()),
            };
            let line = |value: &str| format!(":{}={value}\n", option.key);
            let changed = text.replace(&line(&old), &line(&new));
            assert_ne!(changed, text, "{}", option.key);
            assert_ne!(load(&changed).0, defaults, "{}", option.key);
        }
    }

    #[test]
    fn each_spawn_switch_stops_its_own_creature() {
        let spawning = |file: &str| {
            let config = load(file).0;
            assert!(config.spawns_naturally("minecraft:zombie"));
            (
                config.spawns_naturally("thaumrust_3:angry_zombie"),
                config.spawns_naturally("thaumrust_3:firebat"),
            )
        };
        let off = |key: &str| format!("Monster_Spawning {{\n    B:{key}=false\n}}\n");
        assert_eq!(spawning(""), (true, true));
        assert_eq!(spawning(&off("spawn_angry_zombies")), (false, true));
        assert_eq!(spawning(&off("spawn_fire_bats")), (true, false));
    }

    #[test]
    fn bad_values_go_back_to_the_defaults() {
        let bad = "general {\n I:node_rarity=many\n B:allow_warded_stone=yes\n B:display_aspects=TRUE\n garbage\n}\nresearch {\n I:base_exp_chance=\n I:base_safe_loss=99999999999\n I:base_safe_chance=40\n}\n";
        let (config, text) = load(bad);
        let expected = Config {
            display_aspects: true,
            base_safe_chance: 40,
            ..Config::default()
        };
        assert_eq!(config, expected);
        assert!(text.contains("I:node_rarity=23\n"));
        assert!(text.contains("I:base_safe_chance=40\n"));
    }

    #[test]
    fn remove_aura_nodes_holds_for_one_run() {
        let (config, text) = load("World_Regeneration {\n    B:remove_aura_nodes=true\n}\n");
        assert!(config.remove_aura_nodes);
        assert!(text.contains("B:remove_aura_nodes=false\n"));
        assert!(!load(&text).0.remove_aura_nodes);
    }

    #[test]
    fn the_blacklist_takes_names() {
        assert_eq!(
            block_names("minecraft:iron_door, stone,thaumrust_3:nitor"),
            [
                "minecraft:iron_door",
                "minecraft:stone",
                "thaumrust_3:nitor"
            ]
        );
        assert!(block_names("").is_empty());
        assert!(block_names("71,,Not A Block,a:b:c,:x").is_empty());
    }

    #[test]
    fn entries_of_others_stay_in_the_file() {
        let text = load("general {\n I:mine=4\n}\nextra {\n S:\"a b\"=c\n}\n").1;
        assert!(text.contains("    I:\"mine\"=4\n"));
        assert!(text.contains("\nextra {\n    S:\"a b\"=c\n}\n"));
        assert_eq!(load(&text).1, text);
    }
}
