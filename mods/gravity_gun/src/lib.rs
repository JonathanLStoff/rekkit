//! Gravity Gun's rules, free of the engine so they can be tested headlessly.
//! The engine side is the `hooks/` crate.

/// The mod's id: the namespace of every item, entity and sound it adds.
pub const MOD_ID: &str = "gravity_gun";

pub mod rules;
pub mod settings;
