//! The two settings files, read when the game starts and again when one is saved.
//!
//! What they hold and how a text is read is `gravity::settings`.

use gravity::MOD_ID;
pub use gravity::settings::{BlockMode, EntityMode, Settings};
use gravity::settings::{CLIENT_TEXT, COMMON_TEXT};
use mod_api::*;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

static SETTINGS: LazyLock<RwLock<Arc<Settings>>> = LazyLock::new(RwLock::default);

/// The settings in force; every module reads them here, each time it needs one.
pub fn settings() -> Arc<Settings> {
    SETTINGS
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The files are `config/gravrust_gun-common.toml` and `config/gravrust_gun-client.toml`.
pub fn register_configs(event: &mut RegisterConfigsEvent<'_>) {
    event.configs.extend([
        Config::new(MOD_ID, ConfigKind::Common, COMMON_TEXT),
        Config::new(MOD_ID, ConfigKind::Client, CLIENT_TEXT),
    ]);
}

/// A file was read, for the first time or because it was saved.
pub fn read(config: &ConfigFile) {
    if config.mod_id != MOD_ID {
        return;
    }
    let mut in_force = SETTINGS.write().unwrap_or_else(PoisonError::into_inner);
    let mut settings = Settings::clone(&in_force);
    let problems = match config.kind {
        ConfigKind::Common => settings.read_common(&config.text),
        ConfigKind::Client => settings.read_client(&config.text),
        _ => return,
    };
    *in_force = Arc::new(settings);
    drop(in_force);
    for problem in problems {
        log::warn!("{MOD_ID}: {}: {problem}", config.file);
    }
}

/// `enableSounds` 0: this player hears none of the mod's sounds.
pub fn play_sound(event: &mut PlaySoundEvent<'_>) {
    let ours = event
        .sound
        .as_ref()
        .is_some_and(|sound| is_ours(&sound.identifier));
    if ours && !settings().client.sounds {
        *event.sound = None;
    }
}

fn is_ours(sound: &str) -> bool {
    sound
        .strip_prefix(MOD_ID)
        .is_some_and(|rest| rest.starts_with(':'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_mods_own_sounds_are_dropped() {
        assert!(is_ours("gravrust_gun:pickup"));
        assert!(!is_ours("minecraft:block.stone.place"));
        assert!(!is_ours("gravity_gun_2:pickup"));
    }
}
