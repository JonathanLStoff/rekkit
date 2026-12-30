//! The screen of `/dev/null` and its looks: a box around its block in a hand or on the ground, a
//! frame around its item in a slot.

use std::sync::Arc;

use mod_api::*;
use ox::gadgets::devnull_screen::{BIG_SLOT, INVENTORY, SIZE, SLOT, TOO_DEEP, within};

use super::devnull::{DEVNULL, block_inside, filled, inside, may_hold};
use crate::base::panel::Panel;

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let devnull = r.item_key(DEVNULL);
    r.item_part(devnull, Look);
    r.menu_part(DEVNULL, Menu);
}

struct Menu;

#[mod_api::horizon_part]
impl MenuPart for Menu {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= may_hold(host, event.stack);
        }
    }

    fn menu_slot_changed(&self, host: &dyn Host, event: &mut MenuSlotChangedEvent<'_>) {
        let stack = event.context.slot(MenuContainer::Main, 0);
        if let (Some(player), Some(stack)) = (event.context.player, stack) {
            filled(host, player, stack);
        }
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SIZE[0],
            height: SIZE[1],
            slots: vec![Some(SLOT)],
            inventory_x: INVENTORY[0],
            inventory_y: INVENTORY[1],
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let panel = Panel {
            size: SIZE,
            title: "item.openblocks.devnull",
            frames: &[BIG_SLOT],
            inventory: INVENTORY,
        };
        panel.draw(host, &mut *event.draw, event.origin);
    }
}

struct Look;

#[mod_api::horizon_part]
impl ItemPart for Look {
    /// The game has drawn the frame; what is inside goes over it.
    fn item_decorations(&self, host: &dyn ClientHost, event: &mut ItemDecorationsEvent<'_>) {
        let Some(Some(held)) = inside(host, event.stack) else {
            return;
        };
        let (frame, at) = (event.stack.item(), [event.x, event.y]);
        draw_inside(host, &mut *event.draw, frame, held, at);
    }
}

fn draw_inside(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    frame: ItemKey,
    mut held: ItemStack,
    mut at: [f32; 2],
) {
    let mut size = 16.0;
    for depth in 2..=TOO_DEEP {
        let corner = at;
        (at, size) = within(at, size);
        let Some(next) = inside(host, &held) else {
            draw.item_stack(&held, at, size);
            draw.gui_draw_item_decorations_with(&held, corner, None);
            return;
        };
        if depth == TOO_DEEP {
            draw.item_model(frame, "openblocks:devnull_overload", at, size);
            return;
        }
        draw.item_model(frame, "openblocks:devnull_frame", at, size);
        match next {
            Some(next) => held = next,
            None => return,
        }
    }
}

pub fn register_special_model_renderer(event: &mut RegisterSpecialModelRendererEvent<'_>) {
    event
        .renderers
        .register(DEVNULL.to_owned(), Arc::new(Boxed));
}

/// The box, with the block that is in it in its middle.
struct Boxed;

impl SpecialModelRenderer for Boxed {
    fn extract(
        &self,
        host: &dyn ClientHost,
        stack: &ItemStack,
        _: &Tag,
    ) -> Result<Vec<SpecialModelPart>, String> {
        const SMALLER: f32 = 0.8;
        #[rustfmt::skip]
        let middle = [
            SMALLER, 0.0, 0.0, 0.5,
            0.0, SMALLER, 0.0, 0.5,
            0.0, 0.0, SMALLER, 0.5,
        ];
        let mut parts = vec![SpecialModelPart::new("openblocks:item/devnull_box")];
        if let Some((_, held)) = block_inside(host, stack) {
            let part = SpecialModelPart::stack(held, ItemDisplayContext::None);
            parts.push(part.with_transform(middle));
        }
        Ok(parts)
    }
}
