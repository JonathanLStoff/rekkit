pub const LIMIT: usize = 100;

pub fn summon(demon_type: usize, guardian: bool) -> (&'static str, i32) {
    const GRUNTS: [[&str; 2]; 5] = [
        [
            "blood_magic:minor_demon_grunt",
            "blood_magic:minor_demon_grunt_guardian",
        ],
        [
            "blood_magic:minor_demon_grunt_fire",
            "blood_magic:minor_demon_grunt_guardian_fire",
        ],
        [
            "blood_magic:minor_demon_grunt_ice",
            "blood_magic:minor_demon_grunt_guardian_ice",
        ],
        [
            "blood_magic:minor_demon_grunt_earth",
            "blood_magic:minor_demon_grunt_guardian_earth",
        ],
        [
            "blood_magic:minor_demon_grunt_wind",
            "blood_magic:minor_demon_grunt_guardian_wind",
        ],
    ];
    let name = GRUNTS[demon_type % GRUNTS.len()][usize::from(guardian)];
    (name, if guardian { 3 } else { 1 })
}
