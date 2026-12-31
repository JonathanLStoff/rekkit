use ferris_weaponry::MOD_ID;
use ferris_weaponry::settings::{Settings, TEXT};
use mod_api::*;
use std::sync::{LazyLock, PoisonError, RwLock};

static IN_FORCE: LazyLock<RwLock<Settings>> = LazyLock::new(RwLock::default);

pub fn settings() -> Settings {
    *IN_FORCE.read().unwrap_or_else(PoisonError::into_inner)
}

pub fn register_configs(event: &mut RegisterConfigsEvent<'_>) {
    event
        .configs
        .push(Config::new(MOD_ID, ConfigKind::Common, TEXT));
}

pub fn read(config: &ConfigFile) {
    if config.mod_id != MOD_ID {
        return;
    }
    let (settings, problems) = Settings::parse(&config.text);
    *IN_FORCE.write().unwrap_or_else(PoisonError::into_inner) = settings;
    for problem in problems {
        log::warn!("{}: {problem}", config.file);
    }
}
