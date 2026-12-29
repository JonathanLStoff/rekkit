//! The mod's settings: the original's config defaults, as constants. A switch that is on by
//! default is simply what the code does; one that is off is not written.

use mod_api::{Registrar, RegistrationContext};
use std::{collections::BTreeSet, sync::OnceLock};

/// The power of an armed ore's explosion.
pub const EXPLOSION_POWER: f32 = 2.0;
/// The chance that an ore is armed, in [`EXPLOSION_CHANCE_OF`].
pub const EXPLOSION_CHANCE: u32 = 75;
pub const EXPLOSION_CHANCE_OF: u32 = 1000;

/// How far, in blocks, mining an ore angers zombified piglins.
pub const PIGLIN_RANGE: f64 = 32.0;

/// Hellfish veins tried in each chunk.
pub const HELLFISH_VEINS: u32 = 9;
/// Blocks in one hellfish vein.
pub const HELLFISH_VEIN_SIZE: u32 = 12;

/// The lowest and highest y of every vein, both included.
pub const VEIN_MIN_Y: i32 = 1;
pub const VEIN_MAX_Y: i32 = 126;

static INSTALLED: OnceLock<BTreeSet<String>> = OnceLock::new();

pub fn register(_r: &mut dyn Registrar, ctx: &RegistrationContext) {
    INSTALLED.get_or_init(|| ctx.mods().ids().map(str::to_owned).collect());
}

/// Whether the mod `id` is installed. False for every mod before [`register`] ran.
pub fn installed(id: &str) -> bool {
    INSTALLED.get().is_some_and(|ids| ids.contains(id))
}
