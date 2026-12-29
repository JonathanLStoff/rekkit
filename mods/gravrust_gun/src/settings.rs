//! The two settings files: their default texts, and reading a text into values.
//!
//! A value that cannot be is its default; what was wrong comes back as a list
//! of messages for the log.

use crate::rules::FuelSettings;
use toml::{Table, Value};

/// The `Common` file as written when it is missing.
pub const COMMON_TEXT: &str = r##"# GravRust Gun: what the guns may do. A saved change counts within a second or two.
# "Boolean" is 0 (no) or 1 (yes). A value that cannot be is read as its default.

[graboptions]
# Boolean:
# Can players be grabbed by the gravity gun?
grabablePlayers = 1

# Block grabbing mode (how a grabbed block turns into a block again)
# 1 = Blocks fall to the ground
# 2 = Blocks snap to surroundings
# 3 = Blocks float when released
grabBlockMode = 1

# Entity grabbing mode
# 1 = Most entities
# 2 = Living entities
grabEntityMode = 1

# Boolean:
# Is the block list below a whitelist (only those blocks can be grabbed)?
# 0 makes it a blacklist (those blocks cannot be grabbed).
grabBlockWhitelist = 0

# Boolean:
# Allow grabbing of chest-like blocks?
# Warning! Items can be lost when such a block has nowhere to land.
grabChestTypeAllowed = 1

# Boolean:
# Allow the supercharged gravity gun to grab blocks from a distance?
enableChargedGrabbing = 1

# Do tossed creepers explode when they hit something?
# 0 = No
# 1 = Yes, both guns
# 2 = Yes, supercharged gun only
creeperExplosion = 2

# Block grabbing black/whitelist: names, #tags and states, separated by commas.
# A state names only the properties that matter.
# Example: grabBlockListIDs = "minecraft:dirt, #minecraft:logs, minecraft:oak_log[axis=x]"
grabBlockListIDs = ""

[fuel]
# Boolean:
# Use the custom fuel below instead of glowstone dust?
# graviGunFuel has to be enabled too.
customFuel = 0

# Name of the item to use as custom fuel.
customFuelId = "minecraft:redstone"

# Not used any more: kinds of an item have names of their own now.
customFuelMetadata = 0

# Amount of custom fuel items used.
customFuelAmount = 1

[gravigun]
# Boolean:
# Enable fuel (glowstone dust) for the gravity gun?
# Custom fuel is also possible above, but this has to be enabled.
graviGunFuel = 0
"##;

/// The `Client` file as written when it is missing.
pub const CLIENT_TEXT: &str = r##"# GravRust Gun: what this player sees and hears. A saved change counts within a second or two.
# "Boolean" is 0 (no) or 1 (yes). A value that cannot be is read as its default.

[client]
# Boolean:
# Enable the mod's sounds?
enableSounds = 1

# Boolean:
# Does a sound play when you equip the gravity gun?
equipGraviGunSound = 1

# Boolean:
# Enable the custom model created by mr_hazard|d95? 0 shows the flat sprite in the hand.
customModel = 1

# Force the use of one custom model?
# 0 = Default (by the graphics setting)
# 1 = Simple model
# 2 = Fancy model
forceCustomModel = 0
"##;

/// The item a gun burns without `customFuel`.
pub const DEFAULT_FUEL_ITEM: &str = "minecraft:glowstone_dust";

/// The default of `customFuelId`.
const DEFAULT_CUSTOM_FUEL: &str = "minecraft:redstone";

/// `grabBlockMode`: when a block that was let go becomes a block again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockMode {
    /// 1: on the ground.
    Falls,
    /// 2: as soon as it touches anything.
    Snaps,
    /// 3: at once, in the air too.
    Floats,
}

/// `grabEntityMode`: which entities the guns take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityMode {
    /// 1: most of them.
    Most,
    /// 2: living ones only.
    Living,
}

/// `creeperExplosion`: whose thrown creepers explode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreeperExplosion {
    /// 0
    Never,
    /// 1
    BothGuns,
    /// 2
    SuperchargedOnly,
}

/// `forceCustomModel`: which model the held gun has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForcedModel {
    /// 0: by the graphics setting.
    ByGraphics,
    /// 1
    Simple,
    /// 2
    Fancy,
}

/// One entry of `grabBlockListIDs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListEntry {
    /// Every state of the block with this name.
    Name(String),
    /// Every block in this tag; the name is without its `#`.
    Tag(String),
    /// The block's states that have all these properties.
    State {
        name: String,
        properties: Vec<(String, String)>,
    },
}

impl ListEntry {
    /// Reads `name`, `#tag` or `name[property=value,...]`.
    fn read(text: &str) -> Option<Self> {
        if let Some(tag) = text.strip_prefix('#') {
            return Some(Self::Tag(resource_name(tag)?));
        }
        let Some((name, rest)) = text.split_once('[') else {
            return Some(Self::Name(resource_name(text)?));
        };
        let name = resource_name(name.trim_end())?;
        let properties = rest
            .strip_suffix(']')?
            .split(',')
            .map(|property| {
                let (key, value) = property.split_once('=')?;
                Some((property_word(key)?, property_word(value)?))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self::State { name, properties })
    }

    /// Whether this entry names the block `name` in the state `properties`.
    pub fn matches(
        &self,
        name: &str,
        properties: &[(String, String)],
        in_tag: impl Fn(&str) -> bool,
    ) -> bool {
        match self {
            Self::Name(listed) => listed == name,
            Self::Tag(tag) => in_tag(tag),
            Self::State {
                name: listed,
                properties: wanted,
            } => listed == name && wanted.iter().all(|property| properties.contains(property)),
        }
    }
}

/// What one player sees and hears: the `Client` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientSettings {
    /// `enableSounds`
    pub sounds: bool,
    /// `equipGraviGunSound`
    pub equip_sound: bool,
    /// `customModel`: false for the flat sprite in the hand.
    pub custom_model: bool,
    pub forced_model: ForcedModel,
}

impl Default for ClientSettings {
    fn default() -> Self {
        Self {
            sounds: true,
            equip_sound: true,
            custom_model: true,
            forced_model: ForcedModel::ByGraphics,
        }
    }
}

/// A name in the settings, and what it should name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named<'a> {
    Item(&'a str),
    Block(&'a str),
    /// Without its `#`.
    Tag(&'a str),
    /// `name[property=value,...]`.
    State(&'a str),
}

/// All settings: the `Common` file's, and the `Client` file's in `client`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// `grabablePlayers`
    pub grab_players: bool,
    pub block_mode: BlockMode,
    pub entity_mode: EntityMode,
    /// `grabBlockWhitelist`: `block_list` names the blocks allowed, not those refused.
    pub block_whitelist: bool,
    /// `grabBlockListIDs`
    pub block_list: Vec<ListEntry>,
    /// `grabChestTypeAllowed`
    pub grab_chests: bool,
    /// `enableChargedGrabbing`: the supercharged gun pulls blocks from a distance.
    pub charged_grabbing: bool,
    pub creeper_explosion: CreeperExplosion,
    pub fuel: FuelSettings,
    /// `customFuelId`: the item used when `fuel.custom` is set.
    pub custom_fuel_item: String,
    pub client: ClientSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            grab_players: true,
            block_mode: BlockMode::Falls,
            entity_mode: EntityMode::Most,
            block_whitelist: false,
            block_list: Vec::new(),
            grab_chests: true,
            charged_grabbing: true,
            creeper_explosion: CreeperExplosion::SuperchargedOnly,
            fuel: FuelSettings::default(),
            custom_fuel_item: DEFAULT_CUSTOM_FUEL.to_owned(),
            client: ClientSettings::default(),
        }
    }
}

impl Settings {
    /// The item that pays for a shot.
    pub fn fuel_item(&self) -> &str {
        if self.fuel.custom {
            &self.custom_fuel_item
        } else {
            DEFAULT_FUEL_ITEM
        }
    }

    /// A problem for each name in `customFuelId` and `grabBlockListIDs` that names nothing, by
    /// `exists`. Such a name is kept: it just never matches.
    pub fn names_of_nothing(&self, exists: impl Fn(Named<'_>) -> bool) -> Vec<String> {
        let mut problems = Vec::new();
        let fuel = &self.custom_fuel_item;
        if !exists(Named::Item(fuel)) {
            problems.push(format!("fuel.customFuelId: there is no item `{fuel}`"));
        }
        for entry in &self.block_list {
            let (found, what) = match entry {
                ListEntry::Name(name) => (exists(Named::Block(name)), format!("block `{name}`")),
                ListEntry::Tag(tag) => (exists(Named::Tag(tag)), format!("block tag `#{tag}`")),
                ListEntry::State { name, properties } => {
                    let properties: Vec<String> = properties
                        .iter()
                        .map(|(key, value)| format!("{key}={value}"))
                        .collect();
                    let state = format!("{name}[{}]", properties.join(","));
                    (
                        exists(Named::State(&state)),
                        format!("block state `{state}`"),
                    )
                }
            };
            let problem = format!("graboptions.grabBlockListIDs: there is no {what}");
            if !found && !problems.contains(&problem) {
                problems.push(problem);
            }
        }
        problems
    }

    /// Whether `grabBlockListIDs` names this block; `in_tag` answers for a tag
    /// without its `#`. `rules::block_allowed` says what that means.
    pub fn lists_block(
        &self,
        name: &str,
        properties: &[(String, String)],
        in_tag: impl Fn(&str) -> bool,
    ) -> bool {
        self.block_list
            .iter()
            .any(|entry| entry.matches(name, properties, &in_tag))
    }

    /// Takes every `Common` setting from `text` and returns what was wrong with it.
    pub fn read_common(&mut self, text: &str) -> Vec<String> {
        let mut file = Reader::new(text);
        let defaults = Self::default();
        *self = Self {
            grab_players: file.flag("graboptions", "grabablePlayers", defaults.grab_players),
            block_mode: file.choice(
                "graboptions",
                "grabBlockMode",
                &[
                    (1, BlockMode::Falls),
                    (2, BlockMode::Snaps),
                    (3, BlockMode::Floats),
                ],
                defaults.block_mode,
            ),
            entity_mode: file.choice(
                "graboptions",
                "grabEntityMode",
                &[(1, EntityMode::Most), (2, EntityMode::Living)],
                defaults.entity_mode,
            ),
            block_whitelist: file.flag(
                "graboptions",
                "grabBlockWhitelist",
                defaults.block_whitelist,
            ),
            block_list: file.block_list("graboptions", "grabBlockListIDs"),
            grab_chests: file.flag("graboptions", "grabChestTypeAllowed", defaults.grab_chests),
            charged_grabbing: file.flag(
                "graboptions",
                "enableChargedGrabbing",
                defaults.charged_grabbing,
            ),
            creeper_explosion: file.choice(
                "graboptions",
                "creeperExplosion",
                &[
                    (0, CreeperExplosion::Never),
                    (1, CreeperExplosion::BothGuns),
                    (2, CreeperExplosion::SuperchargedOnly),
                ],
                defaults.creeper_explosion,
            ),
            fuel: FuelSettings {
                enabled: file.flag("gravigun", "graviGunFuel", defaults.fuel.enabled),
                custom: file.flag("fuel", "customFuel", defaults.fuel.custom),
                custom_amount: file.amount("fuel", "customFuelAmount", defaults.fuel.custom_amount),
            },
            custom_fuel_item: file.item("fuel", "customFuelId", &defaults.custom_fuel_item),
            client: self.client.clone(),
        };
        file.problems
    }

    /// Takes every `Client` setting from `text` and returns what was wrong with it.
    pub fn read_client(&mut self, text: &str) -> Vec<String> {
        let mut file = Reader::new(text);
        let defaults = ClientSettings::default();
        self.client = ClientSettings {
            sounds: file.flag("client", "enableSounds", defaults.sounds),
            equip_sound: file.flag("client", "equipGraviGunSound", defaults.equip_sound),
            custom_model: file.flag("client", "customModel", defaults.custom_model),
            forced_model: file.choice(
                "client",
                "forceCustomModel",
                &[
                    (0, ForcedModel::ByGraphics),
                    (1, ForcedModel::Simple),
                    (2, ForcedModel::Fancy),
                ],
                defaults.forced_model,
            ),
        };
        file.problems
    }
}

/// A parsed file and what was wrong in it so far.
struct Reader {
    file: Table,
    problems: Vec<String>,
}

impl Reader {
    fn new(text: &str) -> Self {
        // Some editors start a file with a byte order mark.
        match text.trim_start_matches('\u{feff}').parse::<Table>() {
            Ok(file) => Self {
                file,
                problems: Vec::new(),
            },
            Err(error) => Self {
                file: Table::new(),
                problems: vec![format!("not TOML, every value is its default: {error}")],
            },
        }
    }

    /// The key's value through `read`; the default when it is missing, or when
    /// `read` refuses it, which is a problem.
    fn value<T>(
        &mut self,
        group: &str,
        key: &str,
        default: T,
        read: impl FnOnce(&Value) -> Option<T>,
    ) -> T {
        let Some(value) = self.file.get(group).and_then(|group| group.get(key)) else {
            return default;
        };
        read(value).unwrap_or_else(|| {
            self.problems.push(format!(
                "{group}.{key} cannot be {value}: its default is used"
            ));
            default
        })
    }

    fn choice<T: Copy>(&mut self, group: &str, key: &str, choices: &[(i64, T)], default: T) -> T {
        self.value(group, key, default, |value| {
            let number = value.as_integer()?;
            choices
                .iter()
                .find(|(choice, _)| *choice == number)
                .map(|(_, meaning)| *meaning)
        })
    }

    fn flag(&mut self, group: &str, key: &str, default: bool) -> bool {
        self.choice(group, key, &[(0, false), (1, true)], default)
    }

    fn amount(&mut self, group: &str, key: &str, default: i32) -> i32 {
        self.value(group, key, default, |value| {
            i32::try_from(value.as_integer()?)
                .ok()
                .filter(|amount| *amount >= 0)
        })
    }

    fn item(&mut self, group: &str, key: &str, default: &str) -> String {
        self.value(group, key, default.to_owned(), |value| {
            resource_name(value.as_str()?)
        })
    }

    fn block_list(&mut self, group: &str, key: &str) -> Vec<ListEntry> {
        let text = self.value(group, key, String::new(), |value| {
            value.as_str().map(str::to_owned)
        });
        let mut list = Vec::new();
        for entry in split_entries(&text) {
            match ListEntry::read(entry) {
                Some(entry) => list.push(entry),
                None => self.problems.push(format!(
                    "{group}.{key}: `{entry}` is skipped, not a name, #tag or state"
                )),
            }
        }
        list
    }
}

/// The list's entries: split at the commas outside a state's brackets.
fn split_entries(text: &str) -> impl Iterator<Item = &str> {
    let mut in_state = false;
    text.split(move |c| {
        match c {
            '[' => in_state = true,
            ']' => in_state = false,
            _ => {}
        }
        c == ',' && !in_state
    })
    .map(str::trim)
    .filter(|entry| !entry.is_empty())
}

/// `text` as a full resource name, `minecraft:` when it has no namespace.
fn resource_name(text: &str) -> Option<String> {
    let text = text.trim();
    let (namespace, path) = text.split_once(':').unwrap_or(("minecraft", text));
    let word = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-.".contains(c);
    let good = !namespace.is_empty()
        && !path.is_empty()
        && namespace.chars().all(word)
        && path.chars().all(|c| word(c) || c == '/');
    good.then(|| format!("{namespace}:{path}"))
}

/// A property's name or value.
fn property_word(text: &str) -> Option<String> {
    let text = text.trim();
    let good = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    good.then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::block_allowed;

    fn common(text: &str) -> (Settings, Vec<String>) {
        let mut settings = Settings::default();
        let problems = settings.read_common(text);
        (settings, problems)
    }

    fn client(text: &str) -> (ClientSettings, Vec<String>) {
        let mut settings = Settings::default();
        let problems = settings.read_client(text);
        (settings.client, problems)
    }

    fn list(entries: &str) -> (Settings, Vec<String>) {
        common(&format!("[graboptions]\ngrabBlockListIDs = \"{entries}\""))
    }

    fn axis(value: &str) -> Vec<(String, String)> {
        vec![("axis".to_owned(), value.to_owned())]
    }

    #[test]
    fn the_files_as_written_hold_the_defaults() {
        assert_eq!(common(COMMON_TEXT), (Settings::default(), vec![]));
        assert_eq!(client(CLIENT_TEXT), (ClientSettings::default(), vec![]));
    }

    #[test]
    fn the_files_as_written_have_every_key() {
        let keys = |text: &str| -> Vec<String> {
            let file: Table = text.parse().unwrap();
            let mut keys: Vec<_> = file
                .iter()
                .flat_map(|(group, values)| {
                    let values = values.as_table().unwrap();
                    values.keys().map(move |key| format!("{group}.{key}"))
                })
                .collect();
            keys.sort();
            keys
        };
        assert_eq!(
            keys(COMMON_TEXT),
            [
                "fuel.customFuel",
                "fuel.customFuelAmount",
                "fuel.customFuelId",
                "fuel.customFuelMetadata",
                "graboptions.creeperExplosion",
                "graboptions.enableChargedGrabbing",
                "graboptions.grabBlockListIDs",
                "graboptions.grabBlockMode",
                "graboptions.grabBlockWhitelist",
                "graboptions.grabChestTypeAllowed",
                "graboptions.grabEntityMode",
                "graboptions.grabablePlayers",
                "gravigun.graviGunFuel",
            ]
        );
        assert_eq!(
            keys(CLIENT_TEXT),
            [
                "client.customModel",
                "client.enableSounds",
                "client.equipGraviGunSound",
                "client.forceCustomModel",
            ]
        );
    }

    #[test]
    fn an_empty_file_is_the_defaults() {
        assert_eq!(common(""), (Settings::default(), vec![]));
        assert_eq!(client(""), (ClientSettings::default(), vec![]));
    }

    #[test]
    fn every_value_is_read() {
        let (settings, problems) = common(
            "[graboptions]\ngrabablePlayers = 0\ngrabBlockMode = 3\ngrabEntityMode = 2\n\
             grabBlockWhitelist = 1\ngrabChestTypeAllowed = 0\nenableChargedGrabbing = 0\n\
             creeperExplosion = 1\ngrabBlockListIDs = \"minecraft:dirt\"\n\
             [fuel]\ncustomFuel = 1\ncustomFuelId = \"minecraft:coal\"\ncustomFuelMetadata = 4\n\
             customFuelAmount = 5\n[gravigun]\ngraviGunFuel = 1\n",
        );
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(
            settings,
            Settings {
                grab_players: false,
                block_mode: BlockMode::Floats,
                entity_mode: EntityMode::Living,
                block_whitelist: true,
                block_list: vec![ListEntry::Name("minecraft:dirt".to_owned())],
                grab_chests: false,
                charged_grabbing: false,
                creeper_explosion: CreeperExplosion::BothGuns,
                fuel: FuelSettings {
                    enabled: true,
                    custom: true,
                    custom_amount: 5,
                },
                custom_fuel_item: "minecraft:coal".to_owned(),
                client: ClientSettings::default(),
            }
        );
        let (settings, problems) = client(
            "[client]\nenableSounds = 0\nequipGraviGunSound = 0\ncustomModel = 0\nforceCustomModel = 2",
        );
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(
            settings,
            ClientSettings {
                sounds: false,
                equip_sound: false,
                custom_model: false,
                forced_model: ForcedModel::Fancy,
            }
        );
    }

    #[test]
    fn each_bad_value_is_its_default_and_one_message() {
        for (group, line) in [
            ("graboptions", "grabablePlayers = 2"),
            ("graboptions", "grabablePlayers = \"yes\""),
            ("graboptions", "grabBlockMode = 0"),
            ("graboptions", "grabBlockMode = 9"),
            ("graboptions", "grabEntityMode = 3"),
            ("graboptions", "grabEntityMode = \"two\""),
            ("graboptions", "grabBlockWhitelist = -2"),
            ("graboptions", "grabChestTypeAllowed = -2"),
            ("graboptions", "enableChargedGrabbing = 0.5"),
            ("graboptions", "creeperExplosion = 3"),
            ("graboptions", "grabBlockListIDs = 4"),
            ("gravigun", "graviGunFuel = 7"),
            ("fuel", "customFuel = []"),
            ("fuel", "customFuelId = 331"),
            ("fuel", "customFuelId = \"Red Stone\""),
            ("fuel", "customFuelId = \"\""),
            ("fuel", "customFuelAmount = -1"),
            ("fuel", "customFuelAmount = 99999999999"),
        ] {
            let (settings, problems) = common(&format!("[{group}]\n{line}"));
            assert_eq!(settings, Settings::default(), "{line}");
            assert_eq!(problems.len(), 1, "{line}: {problems:?}");
        }
        for line in [
            "enableSounds = 2",
            "equipGraviGunSound = \"no\"",
            "customModel = -1",
            "forceCustomModel = 3",
        ] {
            let (settings, problems) = client(&format!("[client]\n{line}"));
            assert_eq!(settings, ClientSettings::default(), "{line}");
            assert_eq!(problems.len(), 1, "{line}: {problems:?}");
        }
    }

    #[test]
    fn a_bad_value_leaves_the_others() {
        let (settings, problems) =
            common("[graboptions]\ngrabBlockMode = 9\ngrabEntityMode = 2\ngrabablePlayers = 0");
        assert_eq!(settings.block_mode, BlockMode::Falls);
        assert_eq!(settings.entity_mode, EntityMode::Living);
        assert!(!settings.grab_players);
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn a_file_that_is_not_toml_is_the_defaults() {
        let (settings, problems) = common("[graboptions\ngrabBlockMode = 2");
        assert_eq!(settings, Settings::default());
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn the_two_files_do_not_touch_each_other() {
        let mut settings = Settings::default();
        settings.read_client("[client]\nenableSounds = 0");
        settings.read_common("[graboptions]\ngrabBlockMode = 2");
        assert!(!settings.client.sounds);
        settings.read_client("[client]\nenableSounds = 1");
        assert!(settings.client.sounds);
        assert_eq!(settings.block_mode, BlockMode::Snaps);
    }

    #[test]
    fn the_list_reads_names_tags_and_states() {
        let (settings, problems) = list(
            "minecraft:stone, #minecraft:planks,dirt , ,minecraft:oak_log[axis=x], a:b[c=d, e=2]",
        );
        assert_eq!(problems, Vec::<String>::new());
        assert_eq!(
            settings.block_list,
            [
                ListEntry::Name("minecraft:stone".to_owned()),
                ListEntry::Tag("minecraft:planks".to_owned()),
                ListEntry::Name("minecraft:dirt".to_owned()),
                ListEntry::State {
                    name: "minecraft:oak_log".to_owned(),
                    properties: axis("x"),
                },
                ListEntry::State {
                    name: "a:b".to_owned(),
                    properties: vec![
                        ("c".to_owned(), "d".to_owned()),
                        ("e".to_owned(), "2".to_owned()),
                    ],
                },
            ]
        );
    }

    #[test]
    fn a_bad_entry_is_skipped_with_a_message() {
        for bad in [
            "Stone!",
            "#",
            "a:b:c",
            "oak_log[axis]",
            "oak_log[]",
            "#logs[axis=x]",
        ] {
            let (settings, problems) = list(&format!("{bad}, minecraft:dirt"));
            assert_eq!(
                settings.block_list,
                [ListEntry::Name("minecraft:dirt".to_owned())],
                "{bad}"
            );
            assert_eq!(problems.len(), 1, "{bad}: {problems:?}");
        }
        // Nothing closes the bracket, so the rest belongs to the bad entry.
        let (settings, problems) = list("oak_log[axis=x, minecraft:dirt");
        assert_eq!(settings.block_list, []);
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn each_name_of_nothing_is_a_problem_once() {
        let (settings, _) = common(
            "[graboptions]\ngrabBlockListIDs = \"dirt, nope, nope, #logs, #no, oak_log[axis=x], \
             oak_log[axis=w,a=b]\"\n[fuel]\ncustomFuelId = \"a:b\"",
        );
        let problems = settings.names_of_nothing(|named| {
            matches!(
                named,
                Named::Block("minecraft:dirt")
                    | Named::Tag("minecraft:logs")
                    | Named::State("minecraft:oak_log[axis=x]")
            )
        });
        let named = [
            "item `a:b`",
            "block `minecraft:nope`",
            "block tag `#minecraft:no`",
            "block state `minecraft:oak_log[axis=w,a=b]`",
        ];
        assert_eq!(problems.len(), named.len(), "{problems:?}");
        for (problem, name) in problems.iter().zip(named) {
            assert!(problem.ends_with(name), "{problem}");
        }
        assert!(settings.names_of_nothing(|_| true).is_empty());
    }

    #[test]
    fn each_kind_of_entry_lists_its_blocks() {
        let (settings, _) = list("minecraft:stone, #minecraft:planks, minecraft:oak_log[axis=x]");
        let lists = |name: &str, properties: &[(String, String)]| {
            settings.lists_block(name, properties, |tag| {
                tag == "minecraft:planks" && name.ends_with("_planks")
            })
        };
        assert!(lists("minecraft:stone", &[]));
        assert!(lists("minecraft:birch_planks", &[]));
        assert!(lists("minecraft:oak_log", &axis("x")));
        assert!(!lists("minecraft:oak_log", &axis("y")));
        assert!(!lists("minecraft:birch_log", &axis("x")));
        assert!(!lists("minecraft:dirt", &[]));
    }

    #[test]
    fn the_whitelist_turns_the_list_round() {
        let allowed = |settings: &Settings, name: &str| {
            let listed = settings.lists_block(name, &[], |_| false);
            block_allowed(1.5, listed, settings.block_whitelist, false)
        };
        let (black, _) = common("[graboptions]\ngrabBlockListIDs = \"minecraft:stone\"");
        assert!(!allowed(&black, "minecraft:stone"));
        assert!(allowed(&black, "minecraft:dirt"));
        let (white, _) =
            common("[graboptions]\ngrabBlockWhitelist = 1\ngrabBlockListIDs = \"minecraft:stone\"");
        assert!(allowed(&white, "minecraft:stone"));
        assert!(!allowed(&white, "minecraft:dirt"));
    }

    #[test]
    fn the_fuel_is_glowstone_dust_unless_custom() {
        let (settings, _) = common("[fuel]\ncustomFuelId = \"minecraft:coal\"");
        assert_eq!(settings.fuel_item(), "minecraft:glowstone_dust");
        let (settings, _) = common("[fuel]\ncustomFuel = 1");
        assert_eq!(settings.fuel_item(), "minecraft:redstone");
    }
}
