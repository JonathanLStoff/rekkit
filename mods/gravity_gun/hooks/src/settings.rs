//! The grab and fuel options, with the original's defaults.

use gravity::rules::FuelSettings;
use mod_api::{Registrar, RegistrationContext};
use std::sync::OnceLock;

/// `grabBlockMode`: when a block that was let go becomes a block again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockMode {
    /// 1: on the ground.
    Falls,
    /// 2: as soon as it touches anything.
    Snaps,
    /// 3: at once, in the air too.
    Floats,
}

/// `grabEntityMode`: which entities the guns take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityMode {
    /// 1: most of them.
    Most,
    /// 2: living ones only.
    Living,
}

/// `creeperExplosion`: whose thrown creepers explode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreeperExplosion {
    /// 0
    Never,
    /// 1
    BothGuns,
    /// 2
    SuperchargedOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// `grabablePlayers`
    pub grab_players: bool,
    pub block_mode: BlockMode,
    pub entity_mode: EntityMode,
    /// `grabBlockWhitelist`: `block_list` names the blocks allowed, not those refused.
    pub block_whitelist: bool,
    /// `grabBlockListIDs`: block names, or tags with a leading `#`.
    pub block_list: Vec<String>,
    /// `grabChestTypeAllowed`
    pub grab_chests: bool,
    /// `enableChargedGrabbing`: the supercharged gun pulls blocks from a distance.
    pub charged_grabbing: bool,
    pub creeper_explosion: CreeperExplosion,
    pub fuel: FuelSettings,
    /// `customFuelId`: the item used when `fuel.custom` is set.
    pub custom_fuel_item: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            grab_players: true,
            block_mode: BlockMode::Falls,
            entity_mode: EntityMode::Most,
            block_whitelist: false,
            block_list: Vec::new(),
            grab_chests: true,
            charged_grabbing: true,
            creeper_explosion: CreeperExplosion::SuperchargedOnly,
            fuel: FuelSettings::default(),
            custom_fuel_item: "minecraft:redstone".to_owned(),
        }
    }
}

static SETTINGS: OnceLock<Settings> = OnceLock::new();

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// The options in force; every module reads them here.
pub fn settings() -> &'static Settings {
    SETTINGS.get_or_init(Settings::default)
}
