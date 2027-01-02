pub mod fluids;

pub mod tools;

pub mod lexicon;
pub mod mobs;

#[derive(Default)]
pub struct ThermalFoundation;

impl ThermalFoundation {
    pub const MOD_ID: &'static str = "thermal_foundation";
}
