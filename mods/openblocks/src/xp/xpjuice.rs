use std::borrow::Cow;

pub const NAME: &str = "xpjuice";
pub const ID: &str = "openblocks:xpjuice";

const VANILLA: [&str; 2] = ["water", "lava"];

pub fn id_of(saved: &str) -> Cow<'_, str> {
    if saved == NAME {
        ID.into()
    } else if saved.contains(':') {
        saved.into()
    } else {
        format!("minecraft:{saved}").into()
    }
}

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
    fn a_saved_name_is_short_for_known_fluids_and_comes_back() {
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
