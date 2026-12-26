//! What a vanilla container at the end of a tube takes, by its block: enough to choose a way
//! without putting anything in.

/// Whether every slot of `block` takes any item.
pub fn takes_anything(block: &str) -> bool {
    let Some(name) = block.strip_prefix("minecraft:") else {
        return false;
    };
    name.ends_with("chest")
        || matches!(
            name,
            "barrel" | "hopper" | "dispenser" | "dropper" | "decorated_pot"
        )
        || name.ends_with("_shelf")
}

/// Whether `block` takes `item`, for blocks where putting one in to see would show: a jukebox
/// would play. None for any other.
pub fn takes(block: &str, item: &str) -> Option<bool> {
    let item = item.strip_prefix("minecraft:").unwrap_or(item);
    match block.strip_prefix("minecraft:")? {
        "jukebox" => Some(item.contains("music_disc")),
        "chiseled_bookshelf" => Some(matches!(
            item,
            "book" | "writable_book" | "written_book" | "enchanted_book" | "knowledge_book"
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_containers_take_anything() {
        for block in ["chest", "waxed_copper_chest", "barrel", "hopper"] {
            assert!(takes_anything(&format!("minecraft:{block}")), "{block}");
        }
        for block in ["furnace", "brewing_stand", "red_shulker_box", "jukebox"] {
            assert!(!takes_anything(&format!("minecraft:{block}")), "{block}");
        }
        assert!(!takes_anything("rustpower_2:relay"));
    }

    #[test]
    fn a_jukebox_takes_discs() {
        let jukebox = "minecraft:jukebox";
        assert_eq!(takes(jukebox, "minecraft:music_disc_cat"), Some(true));
        assert_eq!(takes(jukebox, "minecraft:dirt"), Some(false));
        assert_eq!(takes("minecraft:furnace", "minecraft:dirt"), None);
    }
}
