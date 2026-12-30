//! XP juice, the liquid experience, and the names a fluid is saved under.
//!
//! It is held in tanks and buckets only and has no block. To put some into a tank or a machine
//! from a hook: `game.fill_fluid(pos, side, xpjuice::ID, mb, true)` answers what went in, with
//! `false` what would go in; `game.drain_fluid(pos, side, mb, true)` takes some out. They work on
//! every block that holds fluids, this mod's tank and other mods' alike.

use std::borrow::Cow;

/// Its name under the mod's own namespace.
pub const NAME: &str = "xpjuice";
pub const ID: &str = "openblocks:xpjuice";

const VANILLA: [&str; 2] = ["water", "lava"];

/// The id of the fluid a save names. The original had no namespaces: `xpjuice`, `water`.
pub fn id_of(saved: &str) -> Cow<'_, str> {
    if saved == NAME {
        ID.into()
    } else if saved.contains(':') {
        saved.into()
    } else {
        format!("minecraft:{saved}").into()
    }
}

/// The name `id` is saved under: the original's where it had one.
pub fn saved_name(id: &str) -> &str {
    if id == ID {
        return NAME;
    }
    match id.strip_prefix("minecraft:") {
        Some(name) if VANILLA.contains(&name) => name,
        _ => id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_name_is_the_original_s_and_comes_back() {
        for (id, saved) in [
            (ID, "xpjuice"),
            ("minecraft:water", "water"),
            ("minecraft:lava", "lava"),
            ("minecraft:milk", "minecraft:milk"),
            ("other:oil", "other:oil"),
        ] {
            assert_eq!(saved_name(id), saved);
            assert_eq!(id_of(saved), id);
        }
    }
}
