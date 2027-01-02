use mod_api::*;
use std::sync::{Mutex, PoisonError};
use wireless_redstone_cbe::ID;

const DEFAULT: &str = concat!(
    "jammer_range = 10.0\n",
    "jammer_timeout = 60\n",
    "jammer_entity_delay = 5\n",
    "jammer_entity_retry = 10\n",
    "jammer_block_delay = 10\n",
    "bolt_damage_entity = 5.0\n",
    "bolt_damage_player = 3.0\n",
    "sniffer_colour_on = \"FFFF0000\"\n",
    "sniffer_colour_off = \"FF700000\"\n",
    "sniffer_colour_jammed = \"FF707070\"\n",
    "sniffer_colour_private_on = \"FF40F000\"\n",
    "sniffer_colour_private_off = \"FF40A000\"\n",
    "sniffer_border_on = \"FFEE0000\"\n",
    "sniffer_border_off = \"FF500000\"\n",
    "sniffer_border_jammed = \"FF505050\"\n",
    "sniffer_border_private_on = \"FF20E000\"\n",
    "sniffer_border_private_off = \"FF209000\"\n",
);

const SNIFFER_KEYS: [&str; 10] = [
    "sniffer_colour_on",
    "sniffer_colour_off",
    "sniffer_colour_jammed",
    "sniffer_colour_private_on",
    "sniffer_colour_private_off",
    "sniffer_border_on",
    "sniffer_border_off",
    "sniffer_border_jammed",
    "sniffer_border_private_on",
    "sniffer_border_private_off",
];

#[derive(Clone, Copy)]
pub struct Settings {
    pub jammer_range: f64,
    pub jammer_timeout: u32,
    pub jammer_entity_delay: u32,
    pub jammer_entity_retry: u32,
    pub jammer_block_delay: u32,
    pub bolt_damage_entity: f64,
    pub bolt_damage_player: f64,
    pub sniffer: [u32; 10],
}

impl Settings {
    const DEFAULT: Self = Self {
        jammer_range: 10.0,
        jammer_timeout: 60,
        jammer_entity_delay: 5,
        jammer_entity_retry: 10,
        jammer_block_delay: 10,
        bolt_damage_entity: 5.0,
        bolt_damage_player: 3.0,
        sniffer: [
            0xFFFF0000, 0xFF700000, 0xFF707070, 0xFF40F000, 0xFF40A000, 0xFFEE0000, 0xFF500000,
            0xFF505050, 0xFF20E000, 0xFF209000,
        ],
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

pub fn current() -> Settings {
    *SETTINGS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn parse(text: &str) -> Settings {
    let d = Settings::DEFAULT;
    let Ok(table) = toml::from_str::<toml::Table>(text) else {
        return d;
    };
    let mut sniffer = d.sniffer;
    for (slot, key) in sniffer.iter_mut().zip(SNIFFER_KEYS) {
        *slot = hex_or(&table, key, *slot);
    }
    Settings {
        jammer_range: float_or(&table, "jammer_range", d.jammer_range),
        jammer_timeout: uint_or(&table, "jammer_timeout", d.jammer_timeout),
        jammer_entity_delay: uint_or(&table, "jammer_entity_delay", d.jammer_entity_delay),
        jammer_entity_retry: uint_or(&table, "jammer_entity_retry", d.jammer_entity_retry),
        jammer_block_delay: uint_or(&table, "jammer_block_delay", d.jammer_block_delay),
        bolt_damage_entity: float_or(&table, "bolt_damage_entity", d.bolt_damage_entity),
        bolt_damage_player: float_or(&table, "bolt_damage_player", d.bolt_damage_player),
        sniffer,
    }
}

fn float_or(table: &toml::Table, key: &str, default: f64) -> f64 {
    table
        .get(key)
        .and_then(|value| value.as_float().or_else(|| value.as_integer().map(|i| i as f64)))
        .unwrap_or(default)
}

fn uint_or(table: &toml::Table, key: &str, default: u32) -> u32 {
    table
        .get(key)
        .and_then(|value| value.as_integer())
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(default)
}

fn hex_or(table: &toml::Table, key: &str, default: u32) -> u32 {
    table
        .get(key)
        .and_then(|value| value.as_str())
        .and_then(|text| u32::from_str_radix(text, 16).ok())
        .unwrap_or(default)
}
