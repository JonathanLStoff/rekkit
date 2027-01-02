use std::sync::{LazyLock, PoisonError, RwLock};

use mod_api::*;

const MOD_ID: &str = "mrfs";
const KEY: &str = "ForceFieldMaster";
const DEFAULT_TEXT: &str = "ForceFieldMaster = \"nobody\"\n";

static ADMINS: LazyLock<RwLock<Vec<String>>> = LazyLock::new(RwLock::default);

pub fn admins() -> Vec<String> {
    ADMINS
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

pub fn register(event: &mut RegisterConfigsEvent<'_>) {
    event.configs.push(mod_api::Config::new(
        MOD_ID,
        ConfigKind::Common,
        DEFAULT_TEXT,
    ));
}

pub fn read(file: &ConfigFile) {
    if file.mod_id != MOD_ID {
        return;
    }
    let names = file
        .text
        .lines()
        .filter_map(|line| line.trim().strip_prefix(KEY))
        .filter_map(|rest| rest.trim_start().strip_prefix('='))
        .map(|value| value.trim().trim_matches('"'))
        .flat_map(|value| value.split(';'))
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect();
    *ADMINS.write().unwrap_or_else(PoisonError::into_inner) = names;
}
