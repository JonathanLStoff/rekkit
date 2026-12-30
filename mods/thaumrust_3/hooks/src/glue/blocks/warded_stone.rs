//! The warded stones' own parts: pistons, the colour's tooltip line and the creative tab. The rest is in
//! [`super::warding`], shared by all warded blocks.

use crate::glue::net;
use crate::glue::tooltip::GREY;
use mod_api::*;
use tc::warded_stone::{STONES, hidden_in};

pub fn register(r: &mut dyn Registrar) {
    for (name, colour) in STONES {
        let id = format!("thaumrust_3:{name}");
        let block = r.block_key(&id);
        r.block_part(block, Stone);
        let item = r.item_key(&id);
        r.item_part(item, StoneItem { colour });
    }
}

struct Stone;

#[mod_api::horizon_part]
impl BlockPart for Stone {
    /// Whatever the `allow_warded_stone` option says (`getMobilityFlag` is 2).
    fn piston_push_reaction(&self, _: &mut PistonPushReactionEvent) -> Option<PushReaction> {
        Some(PushReaction::Immoveable)
    }
}

struct StoneItem {
    colour: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for StoneItem {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((Text::literal(self.colour), GREY));
    }
}

/// `edit_creative_mode_tab_contents`: without wards the stones are in no tab.
pub fn creative_tab(host: &dyn Host, event: &mut EditCreativeModeTabContentsEvent<'_>) {
    let enforced = net::config_on(host, event.side).allow_warded_stone;
    if !hidden_in(&event.tab.to_string(), enforced) {
        return;
    }
    for (name, _) in STONES {
        let id = Identifier::parse(&format!("thaumrust_3:{name}")).ok();
        if let Some(item) = id.and_then(|id| host.item_key(&id)) {
            let stack = ItemStack::of(item);
            event.edits.push(CreativeTabEdit::Remove { stack });
        }
    }
}
