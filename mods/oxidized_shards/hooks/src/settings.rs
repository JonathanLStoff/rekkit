//! The mod's config file.

use std::sync::atomic::{AtomicI32, Ordering};

use mod_api::*;

const MOD_ID: &str = "oxidized_shards";
const FILE: &str = "oxidized_shards.toml";
const DEFAULT: i32 = 200;

static BETWEEN_TIERS: AtomicI32 = AtomicI32::new(DEFAULT);

/// Attaches this module's parts.
pub fn register(_: &mut dyn Registrar) {}

/// The souls a shard gains from a spawner.
pub fn between_tiers() -> i32 {
    BETWEEN_TIERS.load(Ordering::Relaxed)
}

/// The text of a new config file.
fn default_text() -> String {
    format!(
        "\
[general]
# The souls a Soul Shard gains when it is used on a monster spawner of its mob.
# A whole number from 0; the default is {DEFAULT}.
between_Tiers = {DEFAULT}
"
    )
}

/// The config files the mod keeps.
pub fn register_configs(_: HostSide, event: &mut RegisterConfigsEvent<'_>) {
    event.configs.push(own_config());
}

/// `config/oxidized_shards.toml`, a kind the window and a dedicated server both read.
fn own_config() -> Config {
    let mut config = Config::new(MOD_ID, ConfigKind::Common, &default_text());
    FILE.clone_into(&mut config.file);
    config
}

/// A registered config was read; every mod hears every config.
pub fn config_loading(_: HostSide, event: &mut ConfigLoadingEvent<'_>) {
    load(&event.config.mod_id, &event.config.text);
}

/// A loaded config's file changed on disk.
pub fn config_reloading(_: HostSide, event: &mut ConfigReloadingEvent<'_>) {
    load(&event.config.mod_id, &event.config.text);
}

/// Takes the setting from a config's text; another mod's is passed over.
pub fn load(mod_id: &str, text: &str) {
    if mod_id != MOD_ID {
        return;
    }
    let value = parse(text).unwrap_or_else(|problem| {
        log::warn!("{FILE}: {problem}; between_Tiers is {DEFAULT}");
        DEFAULT
    });
    BETWEEN_TIERS.store(value, Ordering::Relaxed);
}

/// `between_Tiers` in the `[general]` table of the file's text, or what is
/// wrong with it.
fn parse(text: &str) -> Result<i32, String> {
    let mut in_general = false;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if let Some(table) = line.strip_prefix('[') {
            in_general = table
                .strip_suffix(']')
                .is_some_and(|name| name.trim() == "general");
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if !in_general || key.trim() != "between_Tiers" {
            continue;
        }
        let value = value.trim();
        return match value.parse::<i32>() {
            Ok(souls) if souls >= 0 => Ok(souls),
            Ok(_) => Err(format!("between_Tiers = {value} is negative")),
            Err(_) => Err(format!("between_Tiers = {value} is not a whole number")),
        };
    }
    Err("[general] has no between_Tiers".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_config_carries_the_file_name_and_default_text() {
        let config = own_config();
        assert_eq!(config.mod_id, MOD_ID);
        assert_eq!(config.file, FILE);
        assert_eq!(config.default, default_text());
    }

    #[test]
    fn default_text_gives_the_default() {
        assert_eq!(parse(&default_text()), Ok(DEFAULT));
    }

    #[test]
    fn a_value_is_read() {
        assert_eq!(parse("[general]\nbetween_Tiers = 50\n"), Ok(50));
        assert_eq!(parse("[ general ]\r\nbetween_Tiers=0\r\n"), Ok(0));
        assert_eq!(parse("[general]\nbetween_Tiers = 5000"), Ok(5000));
    }

    #[test]
    fn a_comment_behind_the_value_is_skipped() {
        assert_eq!(
            parse("[general] # all\nbetween_Tiers = 50 # was 200\n"),
            Ok(50)
        );
    }

    #[test]
    fn a_missing_key_is_a_problem() {
        assert!(parse("").is_err());
        assert!(parse("[general]\n# between_Tiers = 50\n").is_err());
        assert!(parse("[other]\nbetween_Tiers = 50\n").is_err());
    }

    #[test]
    fn a_negative_number_is_a_problem() {
        assert!(parse("[general]\nbetween_Tiers = -1\n").is_err());
    }

    #[test]
    fn no_number_is_a_problem() {
        for value in ["", "many", "1.5", "99999999999"] {
            assert!(parse(&format!("[general]\nbetween_Tiers = {value}\n")).is_err());
        }
    }
}
