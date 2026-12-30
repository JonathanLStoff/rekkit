//! The creative tab `tabOpenBlocks` (OpenBlocks.java:245-266): its label, its icon and its entries.
//!
//! The icon is the flag block; the original's vanilla grass fallback is not used. The entries are
//! the same ids as `content/data/openblocks/horizon/creative_tab/openblocks.json`, in declaration
//! order, the eleven materials last in the table's order. The enchanted books are the client list
//! (OpenBlocks.java:255-263): they are added when their enchantments exist.

/// The tab's label key.
pub const TAB_LABEL: &str = "itemGroup.tabOpenBlocks";

/// The item shown as the tab's icon.
pub const TAB_ICON: &str = "openblocks:flag";

/// The tab's entries, in order.
pub const TAB_ENTRIES: &[&str] = &[
    "openblocks:bear_trap",
    "openblocks:bigbutton",
    "openblocks:blockbreaker",
    "openblocks:devnull",
    "openblocks:info_book",
    "openblocks:ladder",
    "openblocks:path",
    "openblocks:pedometer",
    "openblocks:ropeladder",
    "openblocks:scaffolding",
    "openblocks:slimalyzer",
    "openblocks:sonicglasses",
    "openblocks:sponge",
    "openblocks:target",
    "openblocks:village_highlighter",
    "openblocks:block_placer",
    "openblocks:item_dropper",
    "openblocks:gliderwing",
    "openblocks:beam",
    "openblocks:crane_engine",
    "openblocks:crane_magnet",
    "openblocks:line",
    "openblocks:map_controller",
    "openblocks:map_memory",
    "openblocks:assistant_base",
    "openblocks:unprepared_stencil",
    "openblocks:sketching_pencil",
    "openblocks:pointer",
];

/// The enchantments whose enchanted books the client list adds (when they exist).
pub const ENCHANTED_BOOK_ENCHANTMENTS: &[&str] = &[
    "openblocks:explosive",
    "openblocks:laststand",
    "openblocks:flimflam",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_label_and_icon() {
        assert_eq!(TAB_LABEL, "itemGroup.tabOpenBlocks");
        assert_eq!(TAB_ICON, "openblocks:flag");
    }

    #[test]
    fn entries_are_unique_and_end_with_the_materials() {
        let mut seen = std::collections::HashSet::new();
        for e in TAB_ENTRIES {
            assert!(e.starts_with("openblocks:"), "{e}");
            assert!(seen.insert(*e), "duplicate {e}");
        }
        let tail = &TAB_ENTRIES[TAB_ENTRIES.len() - 11..];
        assert_eq!(tail[0], "openblocks:gliderwing");
        assert_eq!(tail[10], "openblocks:pointer");
    }
}
