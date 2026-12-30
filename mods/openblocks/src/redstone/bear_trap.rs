//! The bear trap (`BlockBearTrap`, `TileEntityBearTrap`, `ModelBearTrap`): which mob it catches,
//! when, what it tells a comparator and how its jaws stand.

/// The ticks an opening is given, and how old a trap must be before it catches anything.
pub const OPENING_TICKS: i64 = 15;

/// The jaws' angle in a shut trap, in radians.
const SHUT: f32 = 1.4;

/// The mobs that are no `EntityCreature` in the original: slimes, flyers and the dragon. The
/// phantom came later and flies like them.
const NO_CREATURES: [&str; 6] = [
    "minecraft:slime",
    "minecraft:magma_cube",
    "minecraft:ghast",
    "minecraft:phantom",
    "minecraft:bat",
    "minecraft:ender_dragon",
];

/// Whether a trap can catch the mob type `kind`. Only for mobs: a player or an armor stand is none.
pub fn catches(kind: &str) -> bool {
    !NO_CREATURES.contains(&kind)
}

/// Whether a trap closes on a mob in its cell. `age` counts from the moment its block entity was
/// made (placed or loaded), not from its last opening.
pub fn closes(shut: bool, locked: bool, age: i64) -> bool {
    !shut && !locked && age > OPENING_TICKS
}

/// What a shut trap does in this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    Pin,
    Open,
    Wait,
}

/// `caught`: whether a mob is written down in the trap, `there`: whether it is in the world.
/// A new trap is shut on nothing, so its first tick opens it.
pub fn hold(caught: bool, there: bool, locked: bool, age: i64) -> Hold {
    if locked || !caught {
        Hold::Open
    } else if there {
        Hold::Pin
    } else if age <= OPENING_TICKS {
        // The game may load a chunk's mobs some ticks after its blocks; the original did not.
        Hold::Wait
    } else {
        Hold::Open
    }
}

/// `EnumCreatureAttribute`, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caught {
    Other,
    Undead,
    Arthropod,
}

impl Caught {
    pub fn of(undead: bool, arthropod: bool) -> Self {
        match (undead, arthropod) {
            (true, _) => Self::Undead,
            (_, true) => Self::Arthropod,
            _ => Self::Other,
        }
    }

    /// The value of the block state's `caught`; an empty trap has `NOTHING`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Other => "other",
            Self::Undead => "undead",
            Self::Arthropod => "arthropod",
        }
    }
}

pub const NOTHING: &str = "none";

/// What a comparator reads from the trap whose state has this `caught`.
pub fn signal(caught: &str) -> i32 {
    [Caught::Other, Caught::Undead, Caught::Arthropod]
        .into_iter()
        .find(|kind| kind.name() == caught)
        .map_or(0, |kind| kind as i32 + 1)
}

/// Where the trap holds its mob: the middle of its cell, on the floor under it.
pub fn holds_at([x, y, z]: [i32; 3]) -> [f64; 3] {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5]
}

/// The angle of the jaws in radians, `ticks` after the trap opened.
pub fn jaw(shut: bool, ticks: f32) -> f32 {
    if shut {
        SHUT
    } else {
        (SHUT - ticks / OPENING_TICKS as f32).max(0.0)
    }
}

/// A box of the original's model: its low corner and size in pixels, its place on the texture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub at: [f32; 3],
    pub size: [f32; 3],
    pub offset: [f32; 2],
}

const fn part(at: [f32; 3], size: [f32; 3], offset: [f32; 2]) -> Part {
    Part { at, size, offset }
}

const fn spike(x: f32, z: f32) -> Part {
    part([x, -2.0, z], [1.0, 2.0, 1.0], [0.0, 8.0])
}

/// Measured from the hinge both jaws turn about, y down.
pub const LEFT_JAW: [Part; 8] = [
    part([0.5, 0.0, 7.0], [6.0, 1.0, 1.0], [0.0, 6.0]),
    part([0.5, 0.0, -8.0], [6.0, 1.0, 1.0], [0.0, 4.0]),
    part([6.5, 0.0, -8.0], [1.0, 1.0, 16.0], [0.0, 0.0]),
    spike(6.5, -8.0),
    spike(6.5, -4.0),
    spike(6.5, -0.5),
    spike(6.5, 3.0),
    spike(6.5, 7.0),
];

pub const RIGHT_JAW: [Part; 7] = [
    part([-6.5, 0.0, 7.0], [6.0, 1.0, 1.0], [0.0, 6.0]),
    part([-6.5, 0.0, -8.0], [6.0, 1.0, 1.0], [0.0, 4.0]),
    part([-7.5, 0.0, -8.0], [1.0, 1.0, 16.0], [0.0, 0.0]),
    spike(-7.5, -6.0),
    spike(-7.5, -2.0),
    spike(-7.5, 1.5),
    spike(-7.5, 5.0),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closes_only_when_open_unlocked_and_past_fifteen_ticks() {
        assert!(!closes(false, false, 15));
        assert!(closes(false, false, 16));
        assert!(!closes(true, false, 16));
        assert!(!closes(false, true, 16));
    }

    #[test]
    fn a_new_trap_opens_and_a_gone_mob_or_power_lets_go() {
        assert_eq!(hold(false, false, false, 0), Hold::Open);
        assert_eq!(hold(true, true, false, 100), Hold::Pin);
        assert_eq!(hold(true, false, false, 100), Hold::Open);
        assert_eq!(hold(true, true, true, 100), Hold::Open);
    }

    #[test]
    fn a_loaded_trap_waits_for_its_mob() {
        assert_eq!(hold(true, false, false, 15), Hold::Wait);
        assert_eq!(hold(true, false, false, 16), Hold::Open);
    }

    #[test]
    fn the_comparator_reads_the_attribute_plus_one() {
        assert_eq!(signal(NOTHING), 0);
        assert_eq!(signal(Caught::of(false, false).name()), 1);
        assert_eq!(signal(Caught::of(true, false).name()), 2);
        assert_eq!(signal(Caught::of(false, true).name()), 3);
    }

    #[test]
    fn slimes_and_flyers_are_not_caught() {
        assert!(catches("minecraft:cow"));
        assert!(catches("minecraft:squid"));
        assert!(!catches("minecraft:slime"));
        assert!(!catches("minecraft:bat"));
    }

    #[test]
    fn the_jaws_go_on_past_fifteen_ticks_until_they_are_flat() {
        assert_eq!(jaw(true, 100.0), 1.4);
        assert_eq!(jaw(false, 0.0), 1.4);
        assert!((jaw(false, 15.0) - 0.4).abs() < 1e-6);
        assert_eq!(jaw(false, 21.0), 0.0);
    }

    #[test]
    fn holds_in_the_middle_of_the_cell() {
        assert_eq!(holds_at([-1, 64, 2]), [-0.5, 64.0, 2.5]);
    }
}
