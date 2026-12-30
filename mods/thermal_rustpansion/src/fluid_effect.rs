//! The rules of Thermal Foundation's fluids that need no engine: which fluid a block is, and how
//! a fluid changes a moving entity, what it does every 8 ticks, and its redstone signal.

/// The fluids of Thermal Foundation that act on an entity standing in them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fluid {
    Pyrotheum,
    Cryotheum,
    Glowstone,
    Ender,
    Mana,
    Aerotheum,
    Petrotheum,
    Redstone,
    Coal,
    Steam,
}

/// The fluid a world block is, from its id: the still form `thermal_rustpansion:<name>` or the
/// flowing form `thermal_rustpansion:flowing_<name>`. None for any other block.
pub fn fluid_of_block(block: &str) -> Option<Fluid> {
    let name = block.strip_prefix("thermal_rustpansion:")?;
    let name = name.strip_prefix("flowing_").unwrap_or(name);
    Some(match name {
        "pyrotheum" => Fluid::Pyrotheum,
        "cryotheum" => Fluid::Cryotheum,
        "glowstone" => Fluid::Glowstone,
        "ender" => Fluid::Ender,
        "mana" => Fluid::Mana,
        "aerotheum" => Fluid::Aerotheum,
        "petrotheum" => Fluid::Petrotheum,
        "redstone" => Fluid::Redstone,
        "coal" => Fluid::Coal,
        "steam" => Fluid::Steam,
        _ => return None,
    })
}

/// `BlockFluidCryotheum` and `BlockFluidAerotheum` change an entity's motion while it stands in
/// them: the Java multiplies any axis over 0.05 (cryotheum) or any positive sideways axis over
/// 0.1 (aerotheum) by the given factor. Returns the new motion, or None when nothing changes.
pub fn motion_in(fluid: Fluid, motion: [f64; 3]) -> Option<[f64; 3]> {
    let [x, y, z] = motion;
    let mut out = motion;
    match fluid {
        Fluid::Cryotheum => {
            for v in &mut out {
                if *v < -0.05 || *v > 0.05 {
                    *v *= 0.05;
                }
            }
        }
        Fluid::Aerotheum => {
            if x > 0.1 {
                out[0] = 0.1;
            }
            if z > 0.1 {
                out[2] = 0.1;
            }
            if y < -0.2 {
                out[1] = y * 0.5;
            }
        }
        Fluid::Glowstone => {
            if y < -0.2 {
                out[1] = y * 0.5;
            }
        }
        _ => return None,
    }
    (out != motion).then_some(out)
}

/// The signal a fluid block gives on its sides (`BlockFluidRedstone`: 2 * level + 1, where a
/// source is level 0; `BlockFluidMana`: 15). Zero for the other fluids.
pub fn redstone_power(fluid: Fluid, level: i32) -> i32 {
    match fluid {
        Fluid::Redstone => (2 * level + 1).min(15),
        Fluid::Mana => 15,
        _ => 0,
    }
}

/// The potions a living entity of `kind` gets every 8 ticks while it stands in `fluid`, as
/// (name, ticks, amplifier). Cryotheum's are only for a snow golem (`EntityBlizz` and
/// `EntitySnowman` in the Java; the blizz mob's id is not checked here).
pub fn potions(fluid: Fluid, kind: &str) -> &'static [(&'static str, i32, i32)] {
    match fluid {
        Fluid::Glowstone => &[("speed", 120, 0), ("jump_boost", 120, 0)],
        Fluid::Aerotheum => &[("invisibility", 60, 0), ("water_breathing", 600, 0)],
        Fluid::Petrotheum => &[
            ("haste", 600, 2),
            ("night_vision", 600, 0),
            ("resistance", 600, 1),
        ],
        Fluid::Cryotheum if kind == "minecraft:snow_golem" => {
            &[("speed", 120, 0), ("regeneration", 120, 0)]
        }
        _ => &[],
    }
}

/// The cryotheum damage every 8 ticks: blaze 10, any other living entity 2, none for the mobs it
/// turns or a snow golem.
pub fn cryotheum_damage(kind: &str) -> Option<f32> {
    match kind {
        "minecraft:blaze" => Some(10.0),
        "minecraft:zombie" | "minecraft:creeper" | "minecraft:snow_golem" => None,
        _ => Some(2.0),
    }
}

/// The blocks a petrotheum block turns into gravel beside it (`BlockFluidPetrotheum`'s
/// interactions; its `Effect.Extreme` config is off by default and not ported).
pub fn is_stone_like(block: &str) -> bool {
    matches!(
        block,
        "minecraft:stone"
            | "minecraft:cobblestone"
            | "minecraft:stone_bricks"
            | "minecraft:mossy_cobblestone"
    )
}

/// The block a teleport from the fluid at `pos` lands in, for the Java's rolls: x in -8..=8,
/// y in 0..8, z in -8..=8 (`rolls` are the three draws, `nextInt(17)`, `nextInt(8)`, `nextInt(17)`).
pub fn teleport_target(pos: [i32; 3], rolls: [i32; 3]) -> [i32; 3] {
    [
        pos[0] - 8 + rolls[0],
        pos[1] + rolls[1],
        pos[2] - 8 + rolls[2],
    ]
}
