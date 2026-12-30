//! The arcane bore's screen: its panel, the mark on a nearly broken tool and the text (`tc::arcane_bore_screen`).
//! The client works them out from the stacks it sees in the slots.
//!
//! A shift-click is the engine's own: out of the bore from the hotbar's end, into it by `menu_slot_rules`, and nowhere
//! for anything else, as in `ContainerArcaneBore`.

use mod_api::*;
use tc::arcane_bore::{PICKAXE_SLOT, PLACES, SCREEN, SLOTS, WAND_SLOT, Wear};
use tc::arcane_bore_screen::{CORE_PICKAXE, MARK, SCALE, lines, marked};

const PICTURE: &str = "thaumrust_3:gui/gui_arcanebore";

/// Nothing of its own: the bore's block entity part calls [`draw`].
pub fn register(_r: &mut dyn Registrar) {}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    let [x, y] = event.origin;
    let [width, height] = SCREEN;
    let panel = [0.0, 0.0, width, height];
    event
        .draw
        .sprite(PICTURE, panel, [x, y, width, height], None);

    let menu = host.screen_menu();
    let tools: [Option<ItemStack>; SLOTS] =
        std::array::from_fn(|slot| menu.and_then(|menu| menu.slot(host, slot)).flatten());
    for (tool, [left, top]) in tools.iter().zip(PLACES) {
        let wear = tool.as_ref().map(|tool| Wear {
            damage: tool.damage(),
            max: host.max_damage(tool.item()).unwrap_or(0),
        });
        if marked(wear) {
            let at = [x + left, y + top, MARK[2], MARK[3]];
            event.draw.sprite(PICTURE, MARK, at, None);
        }
    }

    let [wand, pickaxe] = [WAND_SLOT, PICKAXE_SLOT].map(|slot| tools[slot].as_ref());
    let enchantments = |tool: Option<&ItemStack>| tool.map(ItemStack::enchantments);
    let core = pickaxe.is_some_and(|tool| tool.item().id(host) == CORE_PICKAXE);
    let wand = enchantments(wand).unwrap_or_default();
    let pickaxe = enchantments(pickaxe).unwrap_or_default();
    for line in lines(&wand, &pickaxe, core) {
        let [left, top] = line.place();
        event
            .draw
            .text_scaled(&line.text, [x + left, y + top], line.color, true, SCALE);
    }
}
