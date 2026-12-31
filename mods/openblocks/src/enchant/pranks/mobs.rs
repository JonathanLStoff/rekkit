//! The pranks with mobs: a squid for a hat, a ride on whatever stands near, and a rain of creepers
//! that hurt nobody (`SquidFilmFlam`, `MountFlimFlam`, `DummyCreepersFlimFlam`).

pub const SQUID: &str = "minecraft:squid";
pub const SQUID_NAMES: [&str; 6] = [
    "Fancy Hat",
    "Hello there!",
    "Look at my hat!",
    "My hat is amazing!",
    "Ceci n'est pas une pipe",
    "???",
];

/// How far a mount may be on each side of the player.
pub const MOUNT_REACH: f64 = 40.0;

pub const CREEPER: &str = "minecraft:creeper";
pub const CREEPERS: u32 = 15;

/// The mobs that walk nowhere by a path; the original's `EntityCreature` are all others.
const NO_CREATURES: [&str; 6] = [
    "minecraft:bat",
    "minecraft:ender_dragon",
    "minecraft:ghast",
    "minecraft:phantom",
    "minecraft:slime",
    "minecraft:magma_cube",
];
const NO_MOUNTS: [&str; 3] = [CREEPER, SQUID, "minecraft:glow_squid"];

/// A box with so much more on each side.
pub fn around([low, high]: [[f64; 3]; 2], reach: f64) -> [[f64; 3]; 2] {
    [low.map(|c| c - reach), high.map(|c| c + reach)]
}

/// Whether the prank may seat a player on such a mob.
pub fn is_mount(kind: &str) -> bool {
    !NO_CREATURES.contains(&kind) && !NO_MOUNTS.contains(&kind)
}

/// Where a creeper starts, for three numbers from 0 to below 1.
pub fn creeper_at([x, y, z]: [f64; 3], [a, b, c]: [f32; 3]) -> [f64; 3] {
    [
        x + 20.0 * (f64::from(a) - 0.5),
        y + f64::from(5.0 * (1.0 + b)),
        z + 20.0 * (f64::from(c) - 0.5),
    ]
}

/// The body of the game's packet that says who rides an entity.
pub fn riders_packet(vehicle: u32, riders: &[u32]) -> Vec<u8> {
    let mut body = Vec::new();
    for number in [vehicle, riders.len() as u32].iter().chain(riders) {
        let mut left = *number;
        while left > 0x7f {
            body.push(left as u8 | 0x80);
            left >>= 7;
        }
        body.push(left as u8);
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creatures_carry_but_no_creeper_and_no_squid() {
        for kind in ["cow", "zombie", "villager", "wolf", "wither", "iron_golem"] {
            assert!(is_mount(&format!("minecraft:{kind}")), "{kind}");
        }
        assert!(is_mount("openblocks:luggage"));
        for kind in ["creeper", "squid", "glow_squid", "slime", "bat", "ghast"] {
            assert!(!is_mount(&format!("minecraft:{kind}")), "{kind}");
        }
    }

    #[test]
    fn creepers_fall_from_five_to_ten_blocks_up() {
        let at = [100.0, 64.0, -7.0];
        assert_eq!(creeper_at(at, [0.0; 3]), [90.0, 69.0, -17.0]);
        assert_eq!(creeper_at(at, [0.5; 3]), [100.0, 71.5, -7.0]);
        let [x, y, z] = creeper_at(at, [0.999_999; 3]);
        assert!(x < 110.0 && y < 74.0 && z < 3.0);
    }

    #[test]
    fn a_box_grows_on_each_side() {
        let grown = around([[0.0, 1.0, 2.0], [1.0, 3.0, 3.0]], 20.0);
        assert_eq!(grown, [[-20.0, -19.0, -18.0], [21.0, 23.0, 23.0]]);
    }

    #[test]
    fn the_packet_has_numbers_of_seven_bits() {
        assert_eq!(riders_packet(5, &[]), [5, 0]);
        assert_eq!(riders_packet(300, &[127, 128]), [0xac, 2, 2, 127, 0x80, 1]);
    }
}
