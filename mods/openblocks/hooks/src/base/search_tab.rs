//! What the creative tabs leave out: everything that is switched off, and from the search two things
//! more. The engine adds every item no tab lists to the search, but the original lists these two
//! nowhere (`BlockCanvasGlass` and `ItemHeightMap` have empty lists): only paint and the cartographer
//! make them.

use mod_api::*;
use ox::base::config::settings;

use super::kind;

const SEARCH_TAB: &str = "minecraft:search";
const HIDDEN: [&str; 2] = ["openblocks:canvasglass", "openblocks:height_map"];

pub fn edit_creative_mode_tab_contents(
    host: &dyn Host,
    event: &mut EditCreativeModeTabContentsEvent<'_>,
) {
    if event.tab.to_string() == SEARCH_TAB {
        let ids = HIDDEN
            .iter()
            .filter_map(|name| Identifier::parse(name).ok());
        for item in ids.filter_map(|id| host.item_key(&id)) {
            event.edits.push(CreativeTabEdit::Remove {
                stack: ItemStack::of(item),
            });
        }
    }
    let settings = settings();
    if settings.switches.has_all() {
        return;
    }
    let tabs = match host.creative_tabs() {
        Ok(tabs) => tabs,
        Err(problem) => {
            log::error!("what is switched off stays in {}: {problem:?}", event.tab);
            return;
        }
    };
    let stacks = tabs.tab(event.tab).map(|tab| &tab.display_items);
    for stack in stacks.into_iter().flatten() {
        if !settings.switches.has(&stack.item().id(host)) {
            let written = as_written(stack);
            event.edits.extend(
                [Some(stack.clone()), written]
                    .into_iter()
                    .flatten()
                    .map(|stack| CreativeTabEdit::Remove { stack }),
            );
        }
    }
}

/// The stack of a kind as the tab's file has it. The engine compares a tab's stacks number type for
/// number type: a file's whole numbers are bytes, but what the engine hands out has floats, and is not
/// found again.
fn as_written(stack: &ItemStack) -> Option<ItemStack> {
    let kind = i8::try_from(kind::of(stack))
        .ok()
        .filter(|&kind| kind != 0)?;
    let mut data = Compound::default();
    data.insert("floats".into(), Tag::List(vec![Tag::Byte(kind)]));
    let mut patch = Compound::default();
    patch.insert(kind::COMPONENT.into(), Tag::Compound(data));
    let mut stack = stack.clone();
    match stack.apply_components(&patch) {
        Ok(_) => Some(stack),
        Err(problem) => {
            log::error!("a kind of what is switched off stays in the tabs: {problem:?}");
            None
        }
    }
}
