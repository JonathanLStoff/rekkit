//! The screens of the four item machines and the five fluid machines, one table row per machine.
//! Slot places are the originals' (`planning/mods/thermal_rustpansion.parts/machines.md`, "Slots" and "GUI").

use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::page::{LABEL, Page};
use thermal::dynamo::DynamoKind;
use thermal::fluid_machine::{self, FluidKind};
use thermal::machine::{Kind, Redstone, SideState};

/// The menus that exist, `thermal_rustpansion:slots_N`: one for each item and fluid machine's slot count.
pub const MENUS: [usize; 6] = [2, 3, 4, 5, 6, 21];

/// The machine a sheet is drawn for.
#[derive(Clone, Copy, PartialEq)]
pub enum Key {
    Item(Kind),
    Fluid(FluidKind),
    Accumulator,
    Insolator,
    Assembler,
    Dynamo(DynamoKind),
    Cell,
}

/// Which way a bar grows from its anchor.
#[derive(Clone, Copy)]
pub enum Grow {
    /// Left to right: the value is the width.
    Right,
    /// Right to left, anchored on the right edge: the value is the width.
    Left,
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

/// The texture layout every screen cuts its bars from; the same place in every texture.
const ENERGY_FROM: [f32; 2] = [208.0, 100.0];
const SCALE_FROM: [f32; 2] = [208.0, 142.0];
const PROGRESS_FROM: [f32; 2] = [208.0, 158.0];
const TANK_LINES_FROM: [f32; 2] = [208.0, 174.0];

/// The full value of each bar in pixels: energy 42, a tank 60 (the scale and progress are 16 and 24).
pub const ENERGY_PX: f32 = 42.0;
pub const TANK_PX: f32 = 60.0;

/// The energy bar at `at`: the machines at (8, 8), the dynamos and cells at (80, 18). `data[0]`.
pub const fn energy(at: [f32; 2]) -> Bar {
    Bar {
        data: 0,
        at,
        from: ENERGY_FROM,
        size: [16.0, ENERGY_PX],
        grow: Grow::Up,
        extra: 0.0,
    }
}

/// The machine's scale (speed) bar, 16 high, bottom up, at `at`.
pub const fn scale(data: usize, at: [f32; 2]) -> Bar {
    Bar {
        data,
        at,
        from: SCALE_FROM,
        size: [16.0, 16.0],
        grow: Grow::Up,
        extra: 0.0,
    }
}

/// The progress arrow, 24 wide and 16 high, at `at`; `grow` is `Right` or `Left` for the mirrored one.
pub const fn progress(data: usize, at: [f32; 2], grow: Grow) -> Bar {
    Bar {
        data,
        at,
        from: PROGRESS_FROM,
        size: [24.0, 16.0],
        grow,
        extra: 0.0,
    }
}

/// `value` of `capacity` in pixels of `full`, clamped; 0 for an empty capacity.
pub fn px(value: u64, capacity: u64, full: f32) -> i32 {
    match capacity {
        0 => 0,
        capacity => (value.min(capacity) as u128 * full as u128 / capacity as u128) as i32,
    }
}

pub const SIDE_IDS: i32 = 40;
const REDSTONE_ROW: usize = 0;
const FIRST_SIDE_ROW: usize = 1;
const FACES: [&str; 6] = ["Down", "Up", "North", "South", "West", "East"];
/// Data `SIDE_AT + face` is that face's state; data `RECONFIG_AT` is 1 while the reconfig augment is in.
pub const SIDE_AT: usize = 8;
pub const RECONFIG_AT: usize = 14;

/// A machine's screen data: its own numbers, padded to `SIDE_AT`, then the side states and the flag.
pub fn with_sides(mut data: Vec<i32>, sides: [usize; 6], reconfig: bool) -> Vec<i32> {
    data.resize(SIDE_AT, 0);
    data.extend(sides.map(|state| state as i32));
    data.resize(RECONFIG_AT, 0);
    data.push(i32::from(reconfig));
    data
}

/// The side button a click at `at` presses, if any.
pub fn side_click(at: [f32; 2]) -> Option<i32> {
    (0..FACES.len())
        .find(|face| inside(tab_rect(FIRST_SIDE_ROW + face), at))
        .map(|face| SIDE_IDS + face as i32)
}

/// The face a side button's id sets.
pub fn side_face(id: i32) -> Option<usize> {
    (SIDE_IDS..SIDE_IDS + 6)
        .contains(&id)
        .then(|| (id - SIDE_IDS) as usize)
}

pub const REDSTONE_ID: i32 = 46;

/// The data index of the redstone code: after the reconfig flag, or after a dynamo's or cell's own values.
fn redstone_at(kind: Key) -> usize {
    match kind {
        Key::Dynamo(_) => 6,
        Key::Cell => 9,
        _ => 15,
    }
}

/// A mode's code in the screen data: 1 off, 2 low, 3 high. Code 0 means the augment is absent.
pub fn redstone_code(mode: Redstone) -> i32 {
    match mode {
        Redstone::Disabled => 1,
        Redstone::Low => 2,
        Redstone::High => 3,
    }
}

/// The code a machine appends to its data: 0 while its redstone augment is out.
pub fn redstone_data(augment: bool, mode: Redstone) -> i32 {
    if augment { redstone_code(mode) } else { 0 }
}

fn redstone_label(code: i32) -> &'static str {
    match code {
        2 => "Low",
        3 => "High",
        _ => "Off",
    }
}

/// The redstone button a click at `at` presses, if any.
pub fn redstone_click(at: [f32; 2]) -> Option<i32> {
    inside(tab_rect(REDSTONE_ROW), at).then_some(REDSTONE_ID)
}

fn side_label(states: &[SideState], state: usize) -> String {
    match states.get(state) {
        Some(side) if side.insert && side.extract => format!("I/O {state}"),
        Some(side) if side.insert => format!("In {state}"),
        Some(side) if side.extract => format!("Out {state}"),
        _ if state == 0 => "Off".to_string(),
        _ => format!("Out {state}"),
    }
}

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
        texture: "thermal_rustpansion:gui/furnace",
        size: [176.0, 166.0],
        slots: &[Some([56.0, 26.0]), Some([116.0, 35.0]), Some([8.0, 53.0])],
        gauges: &[],
        bars: &[
            energy([8.0, 8.0]),
            progress(1, [79.0, 34.0], Grow::Right),
            scale(2, [56.0, 44.0]),
        ],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Item(Kind::Pulverizer),
        title: "Pulverizer",
        texture: "thermal_rustpansion:gui/pulverizer",
        size: [176.0, 166.0],
        slots: &[
            Some([56.0, 26.0]),
            Some([116.0, 26.0]),
            Some([134.0, 26.0]),
            Some([116.0, 53.0]),
            Some([8.0, 53.0]),
        ],
        gauges: &[],
        bars: &[
            energy([8.0, 8.0]),
            progress(1, [79.0, 34.0], Grow::Right),
            scale(2, [56.0, 44.0]),
        ],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Item(Kind::Sawmill),
        title: "Sawmill",
        texture: "thermal_rustpansion:gui/sawmill",
        size: [176.0, 166.0],
        slots: &[
            Some([56.0, 26.0]),
            Some([116.0, 26.0]),
            Some([134.0, 26.0]),
            Some([116.0, 53.0]),
            Some([8.0, 53.0]),
        ],
        gauges: &[],
        bars: &[
            energy([8.0, 8.0]),
            progress(1, [79.0, 34.0], Grow::Right),
            scale(2, [56.0, 44.0]),
        ],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Item(Kind::Smelter),
        title: "Smelter",
        texture: "thermal_rustpansion:gui/smelter",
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
        bars: &[
            energy([8.0, 8.0]),
            progress(1, [79.0, 34.0], Grow::Right),
            scale(2, [44.0, 44.0]),
        ],
        choices: &[],
        inventory_y: 84.0,
    },
];

const FLUID_SHEETS: [Sheet; 5] = [
    Sheet {
        kind: Key::Fluid(FluidKind::Crucible),
        title: "Magma Crucible",
        texture: "thermal_rustpansion:gui/crucible",
        size: [176.0, 166.0],
        slots: &[Some([56.0, 26.0]), Some([8.0, 53.0])],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 60.0],
            data: [2, 3],
        }],
        bars: &[energy([8.0, 8.0]), progress(1, [103.0, 34.0], Grow::Right)],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Transposer),
        title: "Fluid Transposer",
        texture: "thermal_rustpansion:gui/transposer",
        size: [176.0, 166.0],
        slots: &[
            Some([44.0, 19.0]),
            Some([80.0, 19.0]),
            Some([80.0, 49.0]),
            Some([8.0, 53.0]),
        ],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 60.0],
            data: [2, 3],
        }],
        bars: &[energy([8.0, 8.0]), progress(1, [112.0, 19.0], Grow::Right)],
        choices: TRANSPOSER_CHOICES,
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Precipitator),
        title: "Glacial Precipitator",
        texture: "thermal_rustpansion:gui/precipitator",
        size: [176.0, 166.0],
        slots: &[Some([80.0, 49.0]), Some([8.0, 53.0])],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 60.0],
            data: [2, 3],
        }],
        bars: &[energy([8.0, 8.0]), progress(1, [112.0, 49.0], Grow::Left)],
        choices: PRECIPITATOR_CHOICES,
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Extruder),
        title: "Igneous Extruder",
        texture: "thermal_rustpansion:gui/extruder",
        size: [176.0, 166.0],
        slots: &[Some([80.0, 49.0]), None],
        gauges: &[
            Gauge {
                at: [8.0, 9.0],
                size: [16.0, 60.0],
                data: [2, 3],
            },
            Gauge {
                at: [152.0, 9.0],
                size: [16.0, 60.0],
                data: [4, 5],
            },
        ],
        bars: &[
            progress(1, [40.0, 49.0], Grow::Right),
            progress(1, [112.0, 49.0], Grow::Left),
        ],
        choices: EXTRUDER_CHOICES,
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Fluid(FluidKind::Charger),
        title: "Energetic Infuser",
        texture: "thermal_rustpansion:gui/charger",
        size: [176.0, 166.0],
        slots: &[
            Some([44.0, 35.0]),
            Some([80.0, 35.0]),
            Some([125.0, 35.0]),
            Some([8.0, 53.0]),
        ],
        gauges: &[],
        bars: &[energy([8.0, 8.0])],
        choices: &[],
        inventory_y: 84.0,
    },
];

/// The accumulator's and the insolator's screens. The insolator's data: energy px (of 42), progress px (of 24),
/// fluid code, fluid px (of 60), locked (1 or 0), scale px (of 16).
const GROWER_SHEETS: [Sheet; 2] = [
    Sheet {
        kind: Key::Accumulator,
        title: "Atmospheric Accumulator",
        texture: "thermal_rustpansion:gui/accumulator",
        size: [176.0, 166.0],
        slots: &[],
        gauges: &[Gauge {
            at: [152.0, 9.0],
            size: [16.0, 60.0],
            data: [0, 1],
        }],
        bars: &[],
        choices: &[],
        inventory_y: 84.0,
    },
    Sheet {
        kind: Key::Insolator,
        title: "Phytogenic Insolator",
        texture: "thermal_rustpansion:gui/insolator",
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
            size: [16.0, 60.0],
            data: [2, 3],
        }],
        bars: &[
            energy([8.0, 8.0]),
            progress(1, [79.0, 34.0], Grow::Right),
            scale(5, [44.0, 44.0]),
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
    texture: "thermal_rustpansion:gui/assembler",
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
        size: [16.0, 60.0],
        data: [1, 2],
    }],
    bars: &[energy([8.0, 8.0])],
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
        .expect("no thermal_rustpansion menu holds this many slots")
}

/// Whether `at` is inside `rect` (x, y, width, height).
pub fn inside(rect: [f32; 4], at: [f32; 2]) -> bool {
    at[0] >= rect[0] && at[0] < rect[0] + rect[2] && at[1] >= rect[1] && at[1] < rect[1] + rect[3]
}

/// The original's side tab, always open: the width it adds to a 176 pixel screen, and its rows of one button each.
pub const TAB_WIDTH: f32 = 108.0;

pub const fn tab_rect(row: usize) -> [f32; 4] {
    [232.0, 6.0 + 18.0 * row as f32, 48.0, 16.0]
}

pub fn tab(page: &mut Page, rows: &[(&str, &str)]) {
    let rows: Vec<_> = rows
        .iter()
        .map(|&(label, shown)| (label, shown.to_string(), true))
        .collect();
    tab_rows(page, &rows);
}

fn tab_rows(page: &mut Page, rows: &[(&str, String, bool)]) {
    let height = 8.0 + 18.0 * rows.len() as f32;
    page.fill([176.0, 2.0, TAB_WIDTH, height + 2.0], 0xFF00_0000);
    page.fill([176.0, 3.0, TAB_WIDTH - 1.0, height], 0xFFC6_C6C6);
    for (row, (label, shown, pressable)) in rows.iter().enumerate() {
        let rect = tab_rect(row);
        page.text(label, [180.0, rect[1] + 4.0], LABEL);
        if *pressable {
            page.button(rect, shown);
        } else {
            page.text(shown, [rect[0] + 4.0, rect[1] + 4.0], LOCKED);
        }
    }
}

const LOCKED: u32 = 0x80_8080;

fn tab_of(kind: Key, value: &impl Fn(usize) -> i32) -> Vec<(&'static str, String, bool)> {
    if kind == Key::Assembler {
        return Vec::new();
    }
    let code = value(redstone_at(kind));
    let redstone = if code == 0 {
        "None".to_string()
    } else {
        redstone_label(code).to_string()
    };
    let mut rows = vec![("Redstone", redstone, code != 0)];
    let states = match kind {
        Key::Dynamo(_) => return rows,
        Key::Cell => {
            rows.extend(FACES.into_iter().enumerate().map(|(face, name)| {
                let mode = match value(3 + face) {
                    1 => "Out",
                    2 => "In",
                    _ => "Off",
                };
                (name, mode.to_string(), true)
            }));
            return rows;
        }
        Key::Item(kind) => kind.spec().sides,
        Key::Fluid(kind) => kind.spec().sides,
        _ => &[],
    };
    let pressable = value(RECONFIG_AT) != 0;
    rows.extend(FACES.into_iter().enumerate().map(|(face, name)| {
        let state = usize::try_from(value(SIDE_AT + face)).unwrap_or(0);
        (name, side_label(states, state), pressable)
    }));
    rows
}

/// A plain click on a block with a screen opens its menu; a sneaking click is left to the block.
pub fn open_on_click(
    host: &mut dyn ServerHost,
    event: &mut UseWithoutItemEvent<'_>,
) -> Option<InteractionResult> {
    let player = host.player(event.click.player)?;
    let level = player.level(host)?;
    if Game::at(host, level)
        .with_player(event.click.player, None)
        .is_sneaking()
    {
        return None;
    }
    Game::at(host, level)
        .open_menu(event.click.pos, player)
        .then_some(InteractionResult::Success)
}

pub fn screen(sheet: &Sheet) -> Screen {
    let mut slots = sheet.slots.to_vec();
    slots.resize(menu(slots.len()), None);
    let tab = if sheet.kind == Key::Assembler {
        0.0
    } else {
        TAB_WIDTH
    };
    Screen {
        width: sheet.size[0] + tab,
        height: sheet.size[1],
        slots,
        inventory_x: 8.0,
        inventory_y: sheet.inventory_y,
        own_labels: true,
        own_background: true,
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
        Grow::Left => page.part([x + w - length, y], [u + w - length, v], [length, h]),
        Grow::Up => page.part([x, y + h - length], [u, v + h - length], [w, length]),
    }
}

/// A tank's fluid, its foot on the gauge's bottom edge, then the tank's scale lines over it.
fn gauge(page: &mut Page, gauge: &Gauge, value: &impl Fn(usize) -> i32) {
    if let Some(fluid) = fluid_machine::fluid_name(value(gauge.data[0])) {
        let height = value(gauge.data[1]).clamp(0, gauge.size[1] as i32) as f32;
        if height > 0.0 {
            page.fluid(fluid, [gauge.at[0], gauge.at[1] + gauge.size[1]], height);
        }
    }
    page.part(gauge.at, TANK_LINES_FROM, gauge.size);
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
    if sheet.kind == Key::Cell {
        // The receive (data 1) and send (data 2) limits as numbers, at the x of the original's GuiEnergyCell.
        let recv_x = if value(1) < 10 { 32.0 } else { 20.0 };
        page.text(&value(1).to_string(), [recv_x, 44.0], LABEL);
        page.text(&value(2).to_string(), [110.0, 44.0], LABEL);
    }
    let rows = tab_of(sheet.kind, &value);
    if !rows.is_empty() {
        tab_rows(&mut page, &rows);
    }
    page.title(sheet.title, sheet.size[0], 6.0);
    page.text("Inventory", [8.0, sheet.inventory_y - 12.0], LABEL);
}

/// Gives the machine block `name` its slots, and the menu `thermal_rustpansion:slots_N`. Every
/// slot is on every face, so the engine's slot numbers are the machine's own; `sides::provide` applies
/// the machine's side states.
pub fn container(r: &mut dyn Registrar, name: &str, kind: Kind) {
    let block = r.block_key(&format!("thermal_rustpansion:{name}"));
    let spec = kind.spec();
    let count = menu(spec.slot_count);
    r.block_container(
        &block,
        ModContainer {
            slots: count,
            menu: Some(format!("thermal_rustpansion:slots_{count}").as_str().into()),
            inputs: spec.insert_slots.to_vec(),
            outputs: spec.extract_slots.to_vec(),
            faces: std::array::from_fn(|_| (0..spec.slot_count).collect()),
        },
    );
}
