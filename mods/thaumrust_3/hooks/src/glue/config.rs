//! The config file in the game's `config/` folder, read once per run and shared by the server and the client.

use mod_api::*;
use std::sync::{Mutex, PoisonError};
use tc::config::{self, Config};

/// The options, and the file's text that says them.
struct Options {
    config: &'static Config,
    text: String,
}

struct State {
    /// As read at start.
    read: Options,
    /// As commands changed them, until the server stops.
    changed: Option<Options>,
}

impl State {
    fn new(files: &dyn ConfigFiles) -> Self {
        let (config, text) = read(files);
        // The file says false again, the run has the value it was read with.
        let remove = config.remove_aura_nodes.to_string();
        let text = with_option(&text, "remove_aura_nodes", &remove).unwrap_or(text);
        let config = Box::leak(Box::new(config));
        Self {
            read: Options { config, text },
            changed: None,
        }
    }

    fn now(&self) -> &Options {
        self.changed.as_ref().unwrap_or(&self.read)
    }

    fn get(&self, key: &str) -> Result<String, String> {
        let (_, value) = find(&self.now().text, key).ok_or_else(|| format!("No option {key}"))?;
        Ok(format!("{key}: {value}"))
    }

    fn set(&mut self, key: &str, value: &str) -> Result<String, String> {
        let text = with_option(&self.now().text, key, value)?;
        // Never freed, as a reader may keep it: some hundred bytes for each command.
        let config = Box::leak(Box::new(config::load(&text).0));
        self.changed = Some(Options { config, text });
        self.get(key)
    }
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(files: &dyn ConfigFiles, f: impl FnOnce(&mut State) -> R) -> R {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    f(state.get_or_insert_with(|| State::new(files)))
}

/// The options. The first call reads the file, and writes it when it is missing or incomplete; pass `host.config_files()`.
/// `remove_aura_nodes` keeps the value read at start for the whole run.
pub fn current(files: &dyn ConfigFiles) -> &'static Config {
    with(files, |state| state.now().config)
}

/// An option by its name in the file, as `<option>: <value>`.
pub fn option(files: &dyn ConfigFiles, key: &str) -> Result<String, String> {
    with(files, |state| state.get(key))
}

/// Changes an option until the server stops, and answers as [`option`]. The file stays as it is.
pub fn set_option(files: &dyn ConfigFiles, key: &str, value: &str) -> Result<String, String> {
    with(files, |state| state.set(key, value))
}

/// Drops what commands changed.
pub fn server_stopped() {
    let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(state) = state.as_mut() {
        state.changed = None;
    }
}

/// The type letter and the value of an option in the file's text.
fn find<'a>(text: &'a str, key: &str) -> Option<(&'a str, &'a str)> {
    text.lines().find_map(|line| {
        let (name, value) = line.trim().split_once('=')?;
        let (letter, found) = name.split_once(':')?;
        (found == key).then_some((letter, value))
    })
}

/// The text with another value for an option, or why it cannot have that.
fn with_option(text: &str, key: &str, value: &str) -> Result<String, String> {
    let (letter, _) = find(text, key).ok_or_else(|| format!("No option {key}"))?;
    let value = value.trim();
    let value = match letter {
        "I" => value.parse::<i32>().ok().map(|number| number.to_string()),
        "B" => value.parse::<bool>().ok().map(|flag| flag.to_string()),
        _ => (!value.contains(['\n', '\r'])).then(|| value.to_owned()),
    }
    .ok_or_else(|| format!("{key} cannot be \"{value}\""))?;
    let start = format!("{letter}:{key}=");
    let mut out = String::new();
    for line in text.lines() {
        if line.trim().starts_with(&start) {
            out += &format!("{start}{value}\n");
        } else {
            out += &format!("{line}\n");
        }
    }
    Ok(out)
}

/// The options, and the text the file has with them.
fn read(files: &dyn ConfigFiles) -> (Config, String) {
    let path = match ConfigPath::new(config::FILE) {
        Ok(path) => path,
        Err(error) => {
            log::warn!("{}: {error}", config::FILE);
            return config::load("");
        }
    };
    let old = match files.read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(ConfigFileError::NotFound) => String::new(),
        // The file may be fine: use the defaults and leave it alone.
        Err(error) => {
            log::warn!("{} was not read, using the defaults: {error}", config::FILE);
            return config::load("");
        }
    };
    let (values, text) = config::load(&old);
    if text != old
        && let Err(error) = files.write(&path, text.as_bytes())
    {
        log::warn!("{} was not written: {error}", config::FILE);
    }
    (values, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// One file in memory; `Err` is what reading it gives.
    struct Fake(Mutex<Result<Vec<u8>, ConfigFileError>>);

    impl ConfigFiles for Fake {
        fn read(&self, file: &ConfigPath) -> Result<Vec<u8>, ConfigFileError> {
            assert!(file.owned_by(tc::MOD_ID));
            self.0.lock().unwrap().clone()
        }
        fn write(&self, _: &ConfigPath, bytes: &[u8]) -> Result<(), ConfigFileError> {
            *self.0.lock().unwrap() = Ok(bytes.to_vec());
            Ok(())
        }
        fn list(
            &self,
            _: &ConfigPath,
            _: Option<&str>,
            _: u32,
        ) -> Result<Vec<ConfigEntry>, ConfigFileError> {
            Ok(Vec::new())
        }
        fn stat(&self, _: &ConfigPath) -> Result<Option<ConfigStat>, ConfigFileError> {
            Ok(None)
        }
        fn delete(&self, _: &ConfigPath) -> Result<(), ConfigFileError> {
            Ok(())
        }
    }

    #[test]
    fn a_missing_file_is_written_with_the_defaults() {
        let files = Fake(Mutex::new(Err(ConfigFileError::NotFound)));
        assert_eq!(read(&files).0, Config::default());
        let written = files.0.lock().unwrap().clone().unwrap();
        assert_eq!(written, config::load("").1.into_bytes());
    }

    #[test]
    fn an_unreadable_file_is_left_alone() {
        let files = Fake(Mutex::new(Err(ConfigFileError::TooLarge)));
        assert_eq!(read(&files).0, Config::default());
        assert!(files.0.lock().unwrap().is_err());
    }

    #[test]
    fn remove_aura_nodes_is_written_back_as_false() {
        let text = b"World_Regeneration {\n B:remove_aura_nodes=true\n}\n".to_vec();
        let files = Fake(Mutex::new(Ok(text)));
        assert!(read(&files).0.remove_aura_nodes);
        assert!(!read(&files).0.remove_aura_nodes);
    }

    #[test]
    fn a_command_changes_an_option_and_not_the_file() {
        let files = Fake(Mutex::new(Err(ConfigFileError::NotFound)));
        let mut state = State::new(&files);
        let written = files.0.lock().unwrap().clone();
        assert_eq!(state.get("node_rarity").unwrap(), "node_rarity: 23");
        assert_eq!(state.set("node_rarity", "1").unwrap(), "node_rarity: 1");
        assert_eq!(state.set("trees", "true").unwrap(), "trees: true");
        assert_eq!(state.set("regen_key", "a b").unwrap(), "regen_key: a b");
        assert_eq!(
            state.set("portablehole_blacklist", "stone").unwrap(),
            "portablehole_blacklist: stone"
        );
        let config = state.now().config;
        assert_eq!((config.node_rarity, config.regen_trees), (1, true));
        assert_eq!(config.regen_key, "a b");
        assert_eq!(config.portable_hole_blacklist, ["minecraft:stone"]);
        assert_eq!(*state.read.config, Config::default());
        assert_eq!(*files.0.lock().unwrap(), written);
    }

    #[test]
    fn a_wrong_option_or_value_changes_nothing() {
        let mut state = State::new(&Fake(Mutex::new(Err(ConfigFileError::NotFound))));
        assert_eq!(state.get("rarity").unwrap_err(), "No option rarity");
        assert_eq!(state.set("rarity", "1").unwrap_err(), "No option rarity");
        let number = state.set("node_rarity", "many").unwrap_err();
        assert_eq!(number, "node_rarity cannot be \"many\"");
        assert!(state.set("trees", "").is_err());
        assert!(state.changed.is_none());
    }

    #[test]
    fn remove_aura_nodes_outlives_another_change() {
        let text = b"World_Regeneration {\n B:remove_aura_nodes=true\n}\n".to_vec();
        let mut state = State::new(&Fake(Mutex::new(Ok(text))));
        state.set("node_rarity", "1").unwrap();
        assert!(state.now().config.remove_aura_nodes);
    }
}
