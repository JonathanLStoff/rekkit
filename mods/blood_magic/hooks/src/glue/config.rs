use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use blood_magic::config::Config;
use mod_api::*;

const MOD_ID: &str = "blood_magic";

static LIVE: LazyLock<RwLock<Arc<Config>>> = LazyLock::new(RwLock::default);

pub fn get() -> Arc<Config> {
    LIVE.read().unwrap_or_else(PoisonError::into_inner).clone()
}

pub fn register(event: &mut RegisterConfigsEvent<'_>) {
    event.configs.push(mod_api::Config::new(
        MOD_ID,
        ConfigKind::Common,
        &Config::default_text(),
    ));
}

pub fn read(file: &ConfigFile) {
    if file.mod_id != MOD_ID {
        return;
    }
    let options = parse(file);
    *LIVE.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(options);
}

fn parse(file: &ConfigFile) -> Config {
    match Config::parse(&file.text) {
        Ok((options, rejected)) => {
            if !rejected.is_empty() {
                log::warn!(
                    "blood_magic: {}: these options do not fit, their defaults are kept: {}",
                    file.file,
                    rejected.join(", ")
                );
            }
            options
        }
        Err(error) => {
            log::warn!(
                "blood_magic: {} is not read, the defaults are kept: {error}",
                file.file
            );
            Config::default()
        }
    }
}
