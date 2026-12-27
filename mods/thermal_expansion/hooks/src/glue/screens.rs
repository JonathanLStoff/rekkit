//! The screens of the four item machines and the five fluid machines, one table row per machine.
//! Slot places are the originals' (`planning/mods/thermal_expansion.parts/machines.md`, "Slots" and "GUI").

use mod_api::*;
use rekkit_hooks::page::{LABEL, Page};
use thermal::fluid_machine::{self, FluidKind};
use thermal::machine::Kind;

/// The menus that exist, `thermal_expansion:slots_N`: one for each item and fluid machine's slot count.
pub const MENUS: [usize; 6] = [2, 3, 4, 5, 6, 21];

/// The machine a sheet is drawn for.
#[derive(Clone, Copy, PartialEq)]
pub enum Key {
    Item(Kind),
    Fluid(FluidKind),
    Accumulator,
    Insolator,
    Assembler,
}

/// Which way a bar grows from its anchor.
#[derive(Clone, Copy)]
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

/// A tank's gauge: `data[data[0]]` is the fluid's screen code, `data[data[1]]` its height in pixels.
#[derive(Clone, Copy)]
pub struct Gauge {
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub data: [usize; 2],
}

/// A button of a fluid screen, drawn at `rect` and pressed as menu button `id`. Its label is
/// `labels[data[pick]]`, so one button can show the state it is in.
#[derive(Clone, Copy)]
pub struct Choice {
    pub id: i32,
    pub rect: [f32; 4],
    pub labels: &'static [&'static str],
    pub pick: usize,
}

impl Choice {
    fn label(&self, value: &impl Fn(usize) -> i32) -> &'static str {
        let index = usize::try_from(value(self.pick))
            .unwrap_or(0)
            .min(self.labels.len() - 1);
        self.labels[index]
    }
}

#[derive(Clone, Copy)]
pub struct Sheet {
    pub kind: Key,
    pub title: &'static str,
    pub texture: &'static str,
    pub size: [f32; 2],
    /// Slot places in the block's own slot order.
    pub slots: &'static [Option<[f32; 2]>],
    pub gauges: &'static [Gauge],
    pub bars: &'static [Bar],
    pub choices: &'static [Choice],
    /// Top of the player inventory; the hotbar is 58 below it.
    pub inventory_y: f32,
}

/// Energy as the fluid machines draw it: `data[0]` in pixels of 48, bottom up.
const ENERGY: Bar = Bar {
    data: 0,
    at: [8.0, 8.0],
    from: [176.0, 0.0],
    size: [16.0, 48.0],
    grow: Grow::Up,
    extra: 0.0,
};

const PRECIPITATOR_CHOICES: &[Choice] = &[
    Choice {
        id: 0,
        rect: [49.0, 18.0, 18.0, 18.0],
        labels: &["1"],
        pick: 6,
    },
    Choice {
        id: 1,
        rect: [79.0, 18.0, 18.0, 18.0],
        labels: &["2"],
        pick: 6,
    },
    Choice {
        id: 2,
        rect: [109.0, 18.0, 18.0, 18.0],
        labels: &["3"],
        pick: 6,
    },
];

const EXTRUDER_CHOICES: &[Choice] = &[
    Choice {
        id: 0,
        rect: [49.0, 18.0, 18.0, 18.0],
        labels: &["1"],
        pick: 6,
    },
    Choice {
        id: 1,
        rect: [79.0, 18.0, 18.0, 18.0],
        labels: &["2"],
        pick: 6,
    },
    Choice {
        id: 2,
        rect: [109.0, 18.0, 18.0, 18.0],
        labels: &["3"],
        pick: 6,
    },
];

/// Pressing it toggles the Transposer's mode (`set_reverse`).
const TRANSPOSER_CHOICES: &[Choice] = &[Choice {
    id: 0,
    rect: [116.0, 49.0, 20.0, 16.0],
    labels: &["Fill", "Empty"],
    pick: 7,
}];

const SHEETS: [Sheet; 4] = [
    Sheet {
        kind: Key::Item(Kind::Furnace),
        title: "Furnace",
        texture: "thermal_expansion:gui/furnace",
        size: [176.0, 166.0],
        slots: &[Some([56.0, 26.0]), Some([116.0, 35.0]), Some([8.0, 53.0])],
        gauges: &[],
        bars: &[],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Item(Kind::Pulverizer),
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
        gauges: &[],
        bars: &[],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Item(Kind::Sawmill),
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
        gauges: &[],
        bars: &[],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Item(Kind::Smelter),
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
        gauges: &[],
        bars: &[],
        choices: &[],
        inventory_y: 84.0,
    },
];

const FLUID_SHEETS: [Sheet; 5] = [
    Sheet {
        kind: Key::Fluid(FluidKind::Crucible),
        title: "Magma Crucible",
        texture: "thermal_expansion:gui/crucible",
        size: [176.0, 166.0],
        slots: &[Some([56.0, 26.0]), Some([8.0, 53.0])],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 47.0],
            data: [2, 3],
        }],
        bars: &[ENERGY],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Transposer),
        title: "Fluid Transposer",
        texture: "thermal_expansion:gui/transposer",
        size: [176.0, 166.0],
        slots: &[
            Some([44.0, 19.0]),
            Some([80.0, 19.0]),
            Some([80.0, 49.0]),
            Some([8.0, 53.0]),
        ],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 47.0],
            data: [2, 3],
        }],
        bars: &[ENERGY],
        choices: TRANSPOSER_CHOICES,
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Precipitator),
        title: "Glacial Precipitator",
        texture: "thermal_expansion:gui/precipitator",
        size: [176.0, 166.0],
        slots: &[Some([80.0, 49.0]), Some([8.0, 53.0])],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 47.0],
            data: [2, 3],
        }],
        bars: &[ENERGY],
        choices: PRECIPITATOR_CHOICES,
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Extruder),
        title: "Igneous Extruder",
        texture: "thermal_expansion:gui/extruder",
        size: [176.0, 166.0],
        slots: &[Some([80.0, 49.0]), None],
        gauges: &[
            Gauge {
                at: [8.0, 9.0],
                size: [16.0, 47.0],
                data: [2, 3],
            },
            Gauge {
                at: [152.0, 9.0],
                size: [16.0, 47.0],
                data: [4, 5],
            },
        ],
        bars: &[],
        choices: EXTRUDER_CHOICES,
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Charger),
        title: "Energetic Infuser",
        texture: "thermal_expansion:gui/charger",
        size: [176.0, 166.0],
        slots: &[
            Some([44.0, 35.0]),
            Some([80.0, 35.0]),
            Some([125.0, 35.0]),
            Some([8.0, 53.0]),
        ],
        gauges: &[],
        bars: &[ENERGY],
        choices: &[],
        inventory_y: 84.0,
    },
];

/// The accumulator's and the insolator's screens. The insolator's data: energy px (of 48), progress px (of 24),
/// fluid code, fluid px (of 47), locked (1 or 0).
const GROWER_SHEETS: [Sheet; 2] = [
    Sheet {
        kind: Key::Accumulator,
        title: "Atmospheric Accumulator",
        texture: "thermal_expansion:gui/accumulator",
        size: [176.0, 166.0],
        slots: &[],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 47.0],
            data: [0, 1],
        }],
        bars: &[],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Insolator,
        title: "Phytogenic Insolator",
        texture: "thermal_expansion:gui/insolator",
        size: [176.0, 166.0],
        slots: &[
            Some([32.0, 26.0]),
            Some([56.0, 26.0]),
            Some([116.0, 26.0]),
            Some([116.0, 53.0]),
            Some([8.0, 53.0]),
        ],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 47.0],
            data: [2, 3],
        }],
        bars: &[
            ENERGY,
            Bar {
                data: 1,
                at: [79.0, 34.0],
                from: [176.0, 16.0],
                size: [24.0, 16.0],
                grow: Grow::Right,
                extra: 0.0,
            },
        ],
        choices: INSOLATOR_CHOICES,
        inventory_y: 84.0,
    },
];

/// Pressing it toggles the insolator's lock (menu button 0).
const INSOLATOR_CHOICES: &[Choice] = &[Choice {
    id: 0,
    rect: [80.0, 53.0, 16.0, 16.0],
    labels: &["Free", "Lock"],
    pick: 4,
}];

/// The sheet of the accumulator or the insolator.
pub fn grower_sheet(kind: Key) -> &'static Sheet {
    GROWER_SHEETS
        .iter()
        .find(|sheet| sheet.kind == kind)
        .expect("every grower has a sheet")
}

/// The sheet of an item machine kind.
pub fn sheet(kind: Kind) -> &'static Sheet {
    SHEETS
        .iter()
        .find(|sheet| sheet.kind == Key::Item(kind))
        .expect("every machine kind has a sheet")
}

/// The sheet of a fluid machine kind.
pub fn fluid_sheet(kind: FluidKind) -> &'static Sheet {
    FLUID_SHEETS
        .iter()
        .find(|sheet| sheet.kind == Key::Fluid(kind))
        .expect("every fluid machine kind has a sheet")
}

/// The cyclic assembler: slots as its container orders them (schematic, output, charge, then the 18
/// buffer slots); its data is energy, the tank's fluid code and height (`assembler::shown`).
const ASSEMBLER_SHEET: Sheet = Sheet {
    kind: Key::Assembler,
    title: "Cyclic Assembler",
    texture: "thermal_expansion:gui/assembler",
    size: [176.0, 205.0],
    slots: &[
        Some([56.0, 34.0]),
        Some([116.0, 35.0]),
        Some([8.0, 53.0]),
        Some([8.0, 74.0]),
        Some([26.0, 74.0]),
        Some([44.0, 74.0]),
        Some([62.0, 74.0]),
        Some([80.0, 74.0]),
        Some([98.0, 74.0]),
        Some([116.0, 74.0]),
        Some([134.0, 74.0]),
        Some([152.0, 74.0]),
        Some([8.0, 92.0]),
        Some([26.0, 92.0]),
        Some([44.0, 92.0]),
        Some([62.0, 92.0]),
        Some([80.0, 92.0]),
        Some([98.0, 92.0]),
        Some([116.0, 92.0]),
        Some([134.0, 92.0]),
        Some([152.0, 92.0]),
    ],
    gauges: &[Gauge {
        at: [152.0, 9.0],
        size: [16.0, 47.0],
        data: [1, 2],
    }],
    bars: &[ENERGY],
    choices: &[],
    inventory_y: 123.0,
};

pub fn assembler_sheet() -> &'static Sheet {
    &ASSEMBLER_SHEET
}

/// The smallest menu that holds `count` slots.
fn menu(count: usize) -> usize {
    MENUS
        .into_iter()
        .find(|&n| n >= count)
        .expect("no thermal_expansion menu holds this many slots")
}

/// Whether `at` is inside `rect` (x, y, width, height).
pub fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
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

/// A tank's fluid, its foot on the gauge's bottom edge.
fn gauge(page: &mut Page, gauge: &Gauge, value: &impl Fn(usize) -> i32) {
    let Some(fluid) = fluid_machine::fluid_name(value(gauge.data[0])) else {
        return;
    };
    let height = value(gauge.data[1]).clamp(0, gauge.size[1] as i32) as f32;
    if height > 0.0 {
        page.fluid(fluid, [gauge.at[0], gauge.at[1] + gauge.size[1]], height);
    }
}

/// Draws the screen of `sheet` over its texture.
pub fn draw(sheet: &Sheet, event: &mut ScreenDrawV2Event<'_>) {
    paint(sheet, event.draw, event.origin, event.data);
}

/// Draws `sheet` at `origin` with the values in `data` (the machine's data), buttons included.
pub fn paint(sheet: &Sheet, draw: &mut dyn DrawContext, origin: [f32; 2], data: &[i32]) {
    let value = |i: usize| data.get(i).copied().unwrap_or(0);
    let mut page = Page::new(draw, origin, sheet.texture, sheet.size);
    for part in sheet.bars {
        bar(&mut page, part, &value);
    }
    for part in sheet.gauges {
        gauge(&mut page, part, &value);
    }
    for choice in sheet.choices {
        page.button(choice.rect, choice.label(&value));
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
