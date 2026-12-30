//! The settings file, `config/ccsensors-common.toml`, read when the game starts and again when it
//! is saved. Ask for a setting each time it is needed: a changed one counts from the next call.

use mod_api::*;
use sensors::modules::{Needs, module};
use sensors::{CHANNELS, MOD_ID, reading::MAX_RANGE};
use std::collections::BTreeSet;
use std::sync::{OnceLock, PoisonError, RwLock};

#[derive(Clone, Copy)]
struct Settings {
    max_channels: i32,
    max_sensor_range: i32,
    reflect: bool,
}

const DEFAULTS: Settings = Settings {
    max_channels: CHANNELS as i32,
    max_sensor_range: MAX_RANGE,
    reflect: false,
};

static SETTINGS: RwLock<Settings> = RwLock::new(DEFAULTS);

fn settings() -> Settings {
    *SETTINGS.read().unwrap_or_else(PoisonError::into_inner)
}

/// How many channels New may give out; the ones in use stay when it is lowered.
pub fn max_channels() -> u8 {
    u8::try_from(settings().max_channels.max(0)).map_or(CHANNELS, |limit| limit.min(CHANNELS))
}

/// How far, in blocks, a sensor looks at most: `sensors::reading::Reader::max_range`.
pub fn max_sensor_range() -> i32 {
    settings().max_sensor_range.clamp(1, MAX_RANGE)
}

/// Whether the Magic card works.
pub fn reflect() -> bool {
    settings().reflect
}

pub fn register_configs(event: &mut RegisterConfigsEvent<'_>) {
    let Settings {
        max_channels,
        max_sensor_range,
        reflect,
    } = DEFAULTS;
    let text = format!(
        "\
[general]
# How many sensor channels the controllers may give out, up to {CHANNELS}.
max_channels = {max_channels}
# How far a sensor looks at most, in blocks, from 1 to {MAX_RANGE}.
max_sensor_range = {max_sensor_range}
# Whether the Magic sensor card, a debugging tool, works.
reflect = {reflect}
"
    );
    event
        .configs
        .push(Config::new(MOD_ID, ConfigKind::Common, &text));
}

/// A config was read, for the first time or because it was saved; every mod hears every config.
pub fn read(config: &ConfigFile) {
    if config.mod_id != MOD_ID {
        return;
    }
    *SETTINGS.write().unwrap_or_else(PoisonError::into_inner) = parse(&config.text);
}

/// The `[general]` table of the file's text. A setting that is missing or no value of its kind
/// has its default.
fn parse(text: &str) -> Settings {
    let mut settings = DEFAULTS;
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
        if !in_general {
            continue;
        }
        let (key, value) = (key.trim(), value.trim());
        let known = match key {
            "max_channels" => value.parse().map(|v| settings.max_channels = v).is_ok(),
            "max_sensor_range" => value.parse().map(|v| settings.max_sensor_range = v).is_ok(),
            "reflect" => value.parse().map(|v| settings.reflect = v).is_ok(),
            _ => continue,
        };
        if !known {
            log::warn!("settings: {key} = {value} is not understood, so its default counts");
        }
    }
    settings
}

static INSTALLED: OnceLock<BTreeSet<String>> = OnceLock::new();

pub fn register(ctx: &RegistrationContext) {
    INSTALLED.get_or_init(|| ctx.mods().ids().map(str::to_owned).collect());
}

/// Whether the mod `id` is in this game. False for every mod before [`register`] ran.
pub fn installed(id: &str) -> bool {
    INSTALLED.get().is_some_and(|ids| ids.contains(id))
}

/// Whether the card of module `number` works here, as `sensors::reading::Reader` answers it.
pub fn module_enabled(number: u8) -> bool {
    module(number).is_some_and(|module| match module.needs {
        Needs::Nothing => true,
        Needs::Mod(id) => installed(id),
        Needs::Never => false,
    })
}
