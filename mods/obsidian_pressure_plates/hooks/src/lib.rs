//! Obsidian Pressure Plates on the engine, run by the `plates` crate's rules.

#[derive(Default)]
pub struct ObsidianPressurePlates;

#[mod_api::horizon_mod]
impl mod_api::Hooks for ObsidianPressurePlates {}
