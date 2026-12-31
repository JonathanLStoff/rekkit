//! What the search tab leaves out. The engine adds every item no tab lists to it, but the original
//! lists these two nowhere (`BlockCanvasGlass` and `ItemHeightMap` have empty lists): only paint and
//! the cartographer make them.

use mod_api::*;

const SEARCH_TAB: &str = "minecraft:search";
const HIDDEN: [&str; 2] = ["openblocks:canvasglass", "openblocks:height_map"];

pub fn edit_creative_mode_tab_contents(
    host: &dyn Host,
    event: &mut EditCreativeModeTabContentsEvent<'_>,
) {
    if event.tab.to_string() != SEARCH_TAB {
        return;
    }
    let ids = HIDDEN
        .iter()
        .filter_map(|name| Identifier::parse(name).ok());
    for item in ids.filter_map(|id| host.item_key(&id)) {
        event.edits.push(CreativeTabEdit::Remove {
            stack: ItemStack::of(item),
        });
    }
}
