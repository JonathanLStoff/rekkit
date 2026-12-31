use crate::config::Config;

const MOST: i32 = 256;

pub const LOCKDOWN: i32 = 1000;

pub fn has_room(members: usize, config: &Config) -> bool {
    members <= config.demon_hoard_limit.clamp(0, MOST) as usize
}

pub fn summon(demon_type: usize, guardian: bool) -> (&'static str, i32) {
    const GRUNTS: [[&str; 2]; 5] = [
        [
            "blood_rust:minor_demon_grunt",
            "blood_rust:minor_demon_grunt_guardian",
        ],
        [
            "blood_rust:minor_demon_grunt_fire",
            "blood_rust:minor_demon_grunt_guardian_fire",
        ],
        [
            "blood_rust:minor_demon_grunt_ice",
            "blood_rust:minor_demon_grunt_guardian_ice",
        ],
        [
            "blood_rust:minor_demon_grunt_earth",
            "blood_rust:minor_demon_grunt_guardian_earth",
        ],
        [
            "blood_rust:minor_demon_grunt_wind",
            "blood_rust:minor_demon_grunt_guardian_wind",
        ],
    ];
    let name = GRUNTS[demon_type % GRUNTS.len()][usize::from(guardian)];
    (name, if guardian { 3 } else { 1 })
}
