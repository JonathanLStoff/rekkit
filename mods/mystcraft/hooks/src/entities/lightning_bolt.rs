use mod_api::*;

pub fn strike(host: &mut dyn ServerHost, level: LevelRef, at: [f64; 3]) -> bool {
    level.strike_lightning(host, at, false)
}
