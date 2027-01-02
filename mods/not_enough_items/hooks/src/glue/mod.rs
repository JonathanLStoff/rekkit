//! One file for each part of the mod's behaviour. Every hook checks the `not_enough_items:`
//! namespace before it acts, so no hook ever sees another mod's.

pub mod buttons;
pub mod enchant;
pub mod net;
pub mod options;
pub mod overlays;
pub mod panel;
pub mod recipes;
pub mod state;
pub mod transfer;

use mod_api::Registrar;

/// Nothing is registered yet: the mod declares no blocks or items.
pub fn register(_r: &mut dyn Registrar) {}
