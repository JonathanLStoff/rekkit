use blood_magic::teleposer;
use mod_api::*;
use rekkit_hooks::page::Page;

use super::registry;

pub const CHEMISTRY_MENU: &str = "blood_magic:alchemic_chemistry_set";
pub const TELEPOSER_MENU: &str = "blood_magic:teleposer";

const LABEL: u32 = 0x404040;

pub struct Panel {
    pub texture: &'static str,
    pub size: [f32; 2],
    pub title: &'static str,
    pub title_at: [f32; 2],

    pub label_at: Option<[f32; 2]>,
    pub inventory: [f32; 2],
    pub slots: &'static [[f32; 2]],
}

pub const CHEMISTRY: Panel = Panel {
    texture: "blood_magic:gui/gui_writing_table",
    size: [176.0, 222.0],
    title: "Alchemic Chemistry Set",
    title_at: [8.0, 6.0],
    label_at: Some([8.0, 130.0]),
    inventory: [8.0, 140.0],
    slots: &[
        [152.0, 110.0],
        [80.0, 18.0],
        [33.0, 52.0],
        [51.0, 110.0],
        [109.0, 110.0],
        [127.0, 52.0],
        [80.0, 67.0],
    ],
};

pub const TELEPOSER: Panel = Panel {
    texture: "blood_magic:gui/gui_teleposer",
    size: [176.0, 121.0],
    title: "Teleposer",
    title_at: [64.0, 5.0],
    label_at: Some([8.0, 29.0]),
    inventory: [8.0, 39.0],
    slots: &[[80.0, 15.0]],
};

pub const HOLDING: Panel = Panel {
    texture: "blood_magic:gui/gui_sigil_of_holding",
    size: [176.0, 121.0],
    title: "Sigil of Holding",
    title_at: [52.0, 4.0],
    label_at: None,
    inventory: [8.0, 39.0],
    slots: &[
        [8.0, 15.0],
        [44.0, 15.0],
        [80.0, 15.0],
        [116.0, 15.0],
        [152.0, 15.0],
    ],
};

pub fn screen(panel: &Panel) -> Screen {
    Screen {
        width: panel.size[0],
        height: panel.size[1],
        slots: panel.slots.iter().map(|at| Some(*at)).collect(),
        inventory_x: panel.inventory[0],
        inventory_y: panel.inventory[1],
        own_labels: true,
        own_background: true,
        ..Screen::default()
    }
}

pub fn draw(ctx: &mut dyn DrawContext, origin: [f32; 2], panel: &Panel) {
    let mut page = Page::new(ctx, origin, panel.texture, panel.size);
    page.text(panel.title, panel.title_at, LABEL);
    if let Some(at) = panel.label_at {
        page.text("Inventory", at, LABEL);
    }
}

#[derive(Clone, Copy)]
pub struct SlotRules;

#[mod_api::horizon_part]
impl MenuPart for SlotRules {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let id = event.stack.item().id(host).to_string();
        event.may_place &= match (event.menu, event.slot) {
            (CHEMISTRY_MENU, 0) => registry::tier_of(&id).is_some(),
            (CHEMISTRY_MENU, 6) => false,
            (TELEPOSER_MENU, _) => teleposer::focus_level(&id).is_some(),
            _ => true,
        };
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(CHEMISTRY_MENU, SlotRules);
    r.menu_part(TELEPOSER_MENU, SlotRules);
}
