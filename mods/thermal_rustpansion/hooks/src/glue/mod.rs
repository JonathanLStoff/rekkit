//! The mod's hooks, one file for each kind of block.

mod assembler;
pub mod bows;
mod carried;
mod cells;
mod conduits;
mod diagrams;
mod dynamos;
mod fluid_machines;
pub mod fluids;
pub mod friends;
mod growers;
pub mod keeps;
pub mod lights;
mod machines;
pub mod names;
pub mod plates;
mod rf_tools;
mod screens;
mod sides;
mod tanks;
mod tesseracts;
pub mod tools;

use mod_api::{ConfigPath, ProjectileImpactEvent, Registrar, ServerHost};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub fn register(r: &mut dyn Registrar) {
    machines::register(r);
    assembler::register(r);
    dynamos::register(r);
    cells::register(r);
    conduits::register(r);
    fluid_machines::register(r);
    tanks::register(r);
    tesseracts::register(r);
    fluids::register(r);
    growers::register(r);
    tools::register(r);
    bows::register(r);
    rf_tools::register(r);
    carried::register(r);
    diagrams::register(r);
    lights::register(r);
    plates::register(r);
    names::register(r);
}

/// The save's JSON file `file`: empty when there is none. A damaged one is kept as `<file>.damaged`, as the next
/// write replaces it.
fn read_saved<T: DeserializeOwned + Default>(host: &dyn ServerHost, file: &str) -> T {
    let Some(Ok(bytes)) = ConfigPath::new(file)
        .ok()
        .map(|path| host.world_data_files().read(&path))
    else {
        return T::default();
    };
    ::serde_json::from_slice(&bytes).unwrap_or_else(|error| {
        log::error!("thermal_rustpansion: {file} is damaged, it starts empty: {error}");
        let kept = ConfigPath::new(&format!("{file}.damaged"));
        if let Ok(path) = kept
            && let Err(error) = host.world_data_files().write(&path, &bytes)
        {
            log::error!("thermal_rustpansion: {file} is not kept aside: {error:?}");
        }
        T::default()
    })
}

fn write_saved<T: Serialize>(host: &dyn ServerHost, file: &str, value: &T) {
    let (Ok(path), Ok(bytes)) = (ConfigPath::new(file), ::serde_json::to_vec(value)) else {
        return;
    };
    if let Err(error) = host.world_data_files().write(&path, &bytes) {
        log::error!("thermal_rustpansion: {file} is not saved: {error:?}");
    }
}

pub fn stopping(host: &dyn ServerHost) {
    plates::stopping(host);
}

pub fn stopped() {
    tesseracts::stopped();
    carried::stopped();
    diagrams::stopped();
    plates::stopped();
    friends::stopped();
    names::stopped();
}

pub fn menu_clicked(
    host: &mut dyn ServerHost,
    uuid: u128,
    window: i32,
    slot: i32,
    button: i32,
    mode: i32,
) {
    carried::clicked(host, uuid, window, slot, button, mode);
    diagrams::clicked(host, uuid, window, slot, button, mode);
}

pub fn menu_closed(uuid: u128, window: i32) {
    carried::closed(uuid, window);
    diagrams::closed(uuid, window);
    names::closed(uuid);
}

pub fn hears_projectile_impacts() -> bool {
    carried::hears()
}

pub fn projectile_impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    carried::impact(host, event);
}
