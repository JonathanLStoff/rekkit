use mod_api::*;
use power_converters::{ID, Settings};
use std::sync::{Mutex, PoisonError};

const DEFAULT: &str = "tax_percent = 5.0\neu_per_mj = 2.5\neu_per_oil = 50\neu_per_lava = 50\nlava_yield_eu = 50\ngeothermal_eu_per_tick = 20\nwater_per_step = 2\nwater_yield_eu = 1\nstrainer_eu_per_tick = 2\njetpack_fuel_per_mb = 468\n";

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

pub fn get() -> Settings {
    *SETTINGS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn parse(text: &str) -> Settings {
    let d = Settings::DEFAULT;
    let Ok(table) = toml::from_str::<toml::Table>(text) else {
        return d;
    };
    Settings {
        tax_percent: float_or(&table, "tax_percent", d.tax_percent),
        eu_per_mj: float_or(&table, "eu_per_mj", d.eu_per_mj),
        eu_per_oil: int_or(&table, "eu_per_oil", d.eu_per_oil),
        eu_per_lava: int_or(&table, "eu_per_lava", d.eu_per_lava),
        lava_yield_eu: int_or(&table, "lava_yield_eu", d.lava_yield_eu),
        geothermal_eu_per_tick: int_or(&table, "geothermal_eu_per_tick", d.geothermal_eu_per_tick),
        water_per_step: int_or(&table, "water_per_step", d.water_per_step),
        water_yield_eu: int_or(&table, "water_yield_eu", d.water_yield_eu),
        strainer_eu_per_tick: int_or(&table, "strainer_eu_per_tick", d.strainer_eu_per_tick),
        jetpack_fuel_per_mb: int_or(&table, "jetpack_fuel_per_mb", d.jetpack_fuel_per_mb),
    }
    .sane()
}

fn float_or(table: &toml::Table, key: &str, default: f64) -> f64 {
    table
        .get(key)
        .and_then(|value| {
            value
                .as_float()
                .or_else(|| value.as_integer().map(|n| n as f64))
        })
        .unwrap_or(default)
}

fn int_or<T: TryFrom<i64>>(table: &toml::Table, key: &str, default: T) -> T {
    table
        .get(key)
        .and_then(|value| value.as_integer())
        .and_then(|n| T::try_from(n).ok())
        .unwrap_or(default)
}
