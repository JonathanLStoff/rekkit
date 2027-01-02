use mod_api::*;
use std::sync::{Mutex, PoisonError};
use tubestuff::ID;

const DEFAULT: &str = "black_hole_animation = true\nblack_hole_particles = true\n";

#[derive(Clone, Copy)]
pub struct Settings {
    pub black_hole_animation: bool,
    pub black_hole_particles: bool,
}

impl Settings {
    const DEFAULT: Self = Self {
        black_hole_animation: true,
        black_hole_particles: true,
    };
}

static SETTINGS: Mutex<Settings> = Mutex::new(Settings::DEFAULT);

pub fn register_config(event: &mut RegisterConfigsEvent<'_>) {
    event
        .configs
        .push(mod_api::Config::new(ID, ConfigKind::Common, DEFAULT));
}

pub fn read_config(file: &ConfigFile) {
    if file.mod_id != ID {
        return;
    }
    *SETTINGS.lock().unwrap_or_else(PoisonError::into_inner) = parse(&file.text);
}

pub fn animation() -> bool {
    SETTINGS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .black_hole_animation
}

pub fn particles() -> bool {
    SETTINGS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .black_hole_particles
}

fn parse(text: &str) -> Settings {
    let d = Settings::DEFAULT;
    let Ok(table) = toml::from_str::<toml::Table>(text) else {
        return d;
    };
    Settings {
        black_hole_animation: bool_or(&table, "black_hole_animation", d.black_hole_animation),
        black_hole_particles: bool_or(&table, "black_hole_particles", d.black_hole_particles),
    }
}

fn bool_or(table: &toml::Table, key: &str, default: bool) -> bool {
    table
        .get(key)
        .and_then(|value| value.as_bool())
        .unwrap_or(default)
}
