use compact_solrust::sun::{DRY_BIOMES, Sky};
use mod_api::*;
use std::sync::atomic::{AtomicU32, Ordering};

const MOD_ID: &str = "compact_solrust";
const DEFAULT: &str = "[general]\nscale_factor = 1\n";

static SCALE: AtomicU32 = AtomicU32::new(1);

pub fn register_config(event: &mut RegisterConfigsEvent<'_>) {
    event
        .configs
        .push(mod_api::Config::new(MOD_ID, ConfigKind::Common, DEFAULT));
}

pub fn read_config(file: &ConfigFile) {
    if file.mod_id != MOD_ID {
        return;
    }
    let scale = toml::from_str::<toml::Table>(&file.text)
        .ok()
        .and_then(|table| table.get("general")?.get("scale_factor")?.as_integer())
        .and_then(|n| u32::try_from(n).ok())
        .filter(|&n| n >= 1)
        .unwrap_or(1);
    SCALE.store(scale, Ordering::Relaxed);
}

pub fn scale_factor() -> u32 {
    SCALE.load(Ordering::Relaxed)
}

pub fn sun_counts_at(host: &dyn ServerHost, level: LevelRef, above: [i32; 3]) -> bool {
    let (rain, thunder) = level.weather(host).unwrap_or((0.0, 0.0));
    let dry_biome = level
        .biome_at(host, above)
        .is_some_and(|biome| DRY_BIOMES.iter().any(|dry| biome == *dry));
    Sky {
        has_sky: level.dimension() == DimensionKey::OVERWORLD,
        day_time: level.day_time(host).unwrap_or(0),
        rain: f64::from(rain),
        thunder: f64::from(thunder),
        dry_biome,
        open_above: level.can_see_sky(host, above).unwrap_or(false),
    }
    .sun_counts()
}
