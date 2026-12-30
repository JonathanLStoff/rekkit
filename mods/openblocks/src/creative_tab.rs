//! The creative tab `tabOpenBlocks` (OpenBlocks.java:245-266): its label and its icon.
//!
//! The icon is the flag block; the original's vanilla grass fallback is not used.
//! The entries are written by the content mod, in declaration order.

/// The tab's label key.
pub const TAB_LABEL: &str = "tabOpenBlocks";

/// The item shown as the tab's icon.
pub const TAB_ICON: &str = "openblocks:flag";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_label_and_icon() {
        assert_eq!(TAB_LABEL, "tabOpenBlocks");
        assert_eq!(TAB_ICON, "openblocks:flag");
    }
}
