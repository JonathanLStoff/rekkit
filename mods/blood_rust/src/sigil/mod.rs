pub mod fluid;
pub mod growth;
pub mod holding;
pub mod spectral;

use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggle {
    Affinity,
    Severance,
    Suppression,
    Bridge,
    Magnetism,
    Whirlwind,
    Harvest,
    Compression,
    Haste,
    FastMiner,
    GreenGrove,
}

impl Toggle {
    pub const ALL: [Toggle; 11] = [
        Toggle::Affinity,
        Toggle::Severance,
        Toggle::Suppression,
        Toggle::Bridge,
        Toggle::Magnetism,
        Toggle::Whirlwind,
        Toggle::Harvest,
        Toggle::Compression,
        Toggle::Haste,
        Toggle::FastMiner,
        Toggle::GreenGrove,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Toggle::Affinity => "blood_rust:sigil_of_elemental_affinity",
            Toggle::Severance => "blood_rust:sigil_of_ender_severance",
            Toggle::Suppression => "blood_rust:sigil_of_supression",
            Toggle::Bridge => "blood_rust:sigil_of_the_phantom_bridge",
            Toggle::Magnetism => "blood_rust:sigil_of_magnetism",
            Toggle::Whirlwind => "blood_rust:sigil_of_the_whirlwind",
            Toggle::Harvest => "blood_rust:harvest_goddess_sigil",
            Toggle::Compression => "blood_rust:sigil_of_compression",
            Toggle::Haste => "blood_rust:sigil_of_haste",
            Toggle::FastMiner => "blood_rust:sigil_of_the_fast_miner",
            Toggle::GreenGrove => "blood_rust:sigil_of_the_green_grove",
        }
    }

    pub fn cost(self, config: &Config) -> i32 {
        match self {
            Toggle::Affinity => config.sigil_elemental_affinity_cost,
            Toggle::Severance => config.sigil_ender_severance_cost,
            Toggle::Compression => config.sigil_compress_cost,
            Toggle::Suppression => config.sigil_suppression_cost,
            Toggle::Bridge => config.sigil_bridge_cost,
            Toggle::Magnetism => config.sigil_magnetism_cost,
            Toggle::Whirlwind => config.sigil_whirlwind_cost,
            Toggle::Harvest => config.sigil_harvest_cost,
            Toggle::Haste => config.sigil_haste_cost,
            Toggle::FastMiner => config.sigil_fast_miner_cost,
            Toggle::GreenGrove => config.sigil_growth_cost,
        }
    }

    pub fn interval(self) -> i64 {
        match self {
            Toggle::Magnetism => 300,
            Toggle::GreenGrove => 100,
            _ => 200,
        }
    }

    pub fn needs_payment(self) -> bool {
        matches!(
            self,
            Toggle::Severance | Toggle::Suppression | Toggle::Harvest | Toggle::Compression
        )
    }

    pub fn spares_creative(self) -> bool {
        !matches!(
            self,
            Toggle::Bridge | Toggle::Magnetism | Toggle::GreenGrove
        )
    }
}

pub fn describe(id: &str) -> Option<&'static [&'static str]> {
    Some(match id.strip_prefix("blood_rust:")? {
        "water_sigil" => &["Infinite water, anyone?"],
        "lava_sigil" => &["Contact with liquid is", "highly unrecommended."],
        "void_sigil" => &["Better than a Swiffer!"],
        "armour_inhibitor" => &["Used to suppress a soul's", "unnatural abilities."],
        "air_sigil" => &["I feel lighter already..."],
        "sigil_of_the_blood_lamp" => &["I see a light!"],
        "divination_sigil" => &["Peer into the soul to", "get the current essence"],
        "sigil_of_sight" => &["When seeing all is not enough"],
        "fluid_sigil" => &["A sigil with a lovely affinity for fluids"],
        "sigil_of_holding" => &["Used to hold several Sigils!"],
        "sigil_of_the_assassin" => &["Time to stay stealthy..."],
        "sigil_of_elemental_affinity" => &[
            "Perfect for a fire-breathing fish",
            "who is afraid of heights!",
        ],
        "sigil_of_ender_severance" => &["Put those endermen in a Dire situation!"],
        "sigil_of_supression" => &["Better than telekinesis"],
        "sigil_of_the_phantom_bridge" => &["Activate to create a bridge", "beneath your feet."],
        "sigil_of_magnetism" => &["I have a very magnetic personality!"],
        "sigil_of_the_whirlwind" => &["Best not to wear a skirt."],
        "harvest_goddess_sigil" => &["You sow what you reap"],
        "sigil_of_compression" => &["Hands of Diamonds"],
        "sigil_of_haste" => &["One dose of caffeine later..."],
        "sigil_of_the_fast_miner" => &["Keep going and going and going..."],
        "sigil_of_the_green_grove" => &["Who needs a green thumb when", "you have a green slate?"],
        _ => return None,
    })
}
