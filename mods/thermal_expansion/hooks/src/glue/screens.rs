//! The screens of the four item machines, one table row per machine. Slot places are the
//! originals' (`planning/mods/thermal_expansion.parts/machines.md`, "Slots" and "GUI").

use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use thermal::machine::Kind;

/// The menus that exist, `thermal_expansion:slots_N`: one for each machine's slot count.
pub const MENUS: [usize; 3] = [3, 5, 6];

/// Which way a bar grows from its anchor.
#[derive(Clone, Copy)]
#[allow(dead_code)] // bars wait for their fill sprites, which are not extracted yet
pub enum Grow {
    /// Left to right: the value is the width.
    Right,
    /// Bottom up: the value is the height and the foot stays on the bottom edge.
    Up,
}

/// A bar drawn at its value (`data[data]`, scaled by the machine), from its place in the texture.
#[derive(Clone, Copy)]
pub struct Bar {
    pub data: usize,
    pub at: [f32; 2],
    pub from: [f32; 2],
    pub size: [f32; 2],
    pub grow: Grow,
    pub extra: f32,
}

#[derive(Clone, Copy)]
pub struct Sheet {
    pub kind: Kind,
    pub title: &'static str,
    pub texture: &'static str,
    pub size: [f32; 2],
    /// Slot places in the block's own slot order.
    pub slots: &'static [Option<[f32; 2]>],
    /// Bars of the machine. None are drawn yet: their fill sprites are not in the extracted assets.
    pub bars: &'static [Bar],
    /// Top of the player inventory; the hotbar is 58 below it.
    pub inventory_y: f32,
}

const SHEETS: [Sheet; 4] = [
    Sheet {
        kind: Kind::Furnace,
        title: "Furnace",
        texture: "thermal_expansion:gui/furnace",
        size: [176.0, 166.0],
        slots: &[Some([56.0, 26.0]), Some([116.0, 35.0]), Some([8.0, 53.0])],
        bars: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Kind::Pulverizer,
        title: "Pulverizer",
        texture: "thermal_expansion:gui/pulverizer",
        size: [176.0, 166.0],
        slots: &[
            Some([56.0, 26.0]),
            Some([116.0, 26.0]),
            Some([134.0, 26.0]),
            Some([116.0, 53.0]),
            Some([8.0, 53.0]),
        ],
        bars: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Kind::Sawmill,
        title: "Sawmill",
        texture: "thermal_expansion:gui/sawmill",
        size: [176.0, 166.0],
        slots: &[
            Some([56.0, 26.0]),
            Some([116.0, 26.0]),
            Some([134.0, 26.0]),
            Some([116.0, 53.0]),
            Some([8.0, 53.0]),
        ],
        bars: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Kind::Smelter,
        title: "Smelter",
        texture: "thermal_expansion:gui/smelter",
        size: [176.0, 166.0],
        slots: &[
            Some([32.0, 26.0]),
            Some([56.0, 26.0]),
            Some([116.0, 26.0]),
            Some([134.0, 26.0]),
            Some([116.0, 53.0]),
            Some([8.0, 53.0]),
        ],
        bars: &[],
        inventory_y: 84.0,
    },
];

/// The sheet of a machine kind.
pub fn sheet(kind: Kind) -> &'static Sheet {
    SHEETS
        .iter()
        .find(|sheet| sheet.kind == kind)
        .expect("every machine kind has a sheet")
}

/// The smallest menu that holds `count` slots.
fn menu(count: usize) -> usize {
    MENUS
        .into_iter()
        .find(|&n| n >= count)
        .expect("no thermal_expansion menu holds this many slots")
}

pub fn screen(sheet: &Sheet) -> Screen {
    let mut slots = sheet.slots.to_vec();
    slots.resize(menu(slots.len()), None);
    Screen {
        width: sheet.size[0],
        height: sheet.size[1],
        slots,
        inventory_x: 8.0,
        inventory_y: sheet.inventory_y,
        own_labels: true,
        ..Screen::default()
    }
}

fn bar(page: &mut Page, bar: &Bar, value: &impl Fn(usize) -> i32) {
    let length = value(bar.data);
    if length <= 0 {
        return;
    }
    let length = length as f32 + bar.extra;
    let [x, y] = bar.at;
    let [u, v] = bar.from;
    let [w, h] = bar.size;
    match bar.grow {
        Grow::Right => page.part([x, y], [u, v], [length, h]),
        Grow::Up => page.part([x, y + h - length], [u, v + h - length], [w, length]),
    }
}

/// Draws the screen of `sheet` over its texture.
pub fn draw(sheet: &Sheet, event: &mut ScreenDrawV2Event<'_>) {
    let data = event.data.to_vec();
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(event.draw, event.origin, sheet.texture, sheet.size);
    for part in sheet.bars {
        bar(&mut page, part, &value);
    }
    page.title(sheet.title, sheet.size[0], 6.0);
    page.text("Inventory", [8.0, sheet.inventory_y - 12.0], LABEL);
}

/// Gives the machine block `name` its slots, and the menu `thermal_expansion:slots_N`. The
/// engine's own sides (hoppers) follow the default side states; `provide` applies the machine's
/// current ones to everything else.
pub fn container(r: &mut dyn Registrar, name: &str, kind: Kind) {
    let block = r.block_key(&format!("thermal_expansion:{name}"));
    let spec = kind.spec();
    let count = menu(spec.slot_count);
    let faces: [Vec<usize>; 6] =
        std::array::from_fn(|side| spec.sides[spec.default_sides[side]].slots.to_vec());
    r.block_container(
        &block,
        ModContainer {
            slots: count,
            menu: Some(format!("thermal_expansion:slots_{count}").as_str().into()),
            inputs: spec.insert_slots.to_vec(),
            outputs: spec.extract_slots.to_vec(),
            faces,
        },
    );
}
