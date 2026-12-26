//! Every screen of the mod in one place, free of the engine: what it draws over its slots, which
//! button a click is, what that button changes, and the data slots the screen reads.

use crate::control::display::{COLS, ROWS};
use crate::control::panel;
use crate::machine::filter::PAINT_COLORS;
use crate::machine::{logistics_gui, project_table, simple_gui, sorter_gui};
use std::collections::HashMap;

type Nbt = HashMap<String, String>;

const LABEL: u32 = 0x0040_4040;
const WHITE: u32 = 0x00FF_FFFF;
const GREEN: u32 = 0x0000_FF00;
const VANILLA_BUTTON: &str = "gui/sprites/widget/button";

/// One thing to draw, positioned from the screen's top left in GUI pixels.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    /// The part `src` (`[x, y, w, h]`) of a texture, tinted `rgb`, over `dst`.
    Sprite {
        name: &'static str,
        src: [f32; 4],
        dst: [f32; 4],
        rgb: u32,
    },
    Fill {
        rect: [f32; 4],
        rgb: u32,
    },
    Text {
        text: String,
        at: [f32; 2],
        rgb: u32,
        shadow: bool,
        /// `at` is the middle of the line, not its left end.
        centered: bool,
    },
}

/// The drawing of one screen, over its own texture.
struct Page {
    texture: &'static str,
    ops: Vec<Op>,
}

impl Page {
    fn new(texture: &'static str, size: [f32; 2]) -> Self {
        let mut page = Self {
            texture,
            ops: Vec::new(),
        };
        page.part([0.0, 0.0], [0.0, 0.0], size);
        page
    }

    /// The `size` part of the texture at `src`, unscaled at `at`.
    fn part(&mut self, at: [f32; 2], src: [f32; 2], size: [f32; 2]) {
        if size[0] > 0.0 && size[1] > 0.0 {
            self.ops.push(Op::Sprite {
                name: self.texture,
                src: [src[0], src[1], size[0], size[1]],
                dst: [at[0], at[1], size[0], size[1]],
                rgb: WHITE,
            });
        }
    }

    /// A gauge filled `n` pixels up from `bottom`; its full 48-pixel bar starts at `src`.
    fn gauge(&mut self, x: f32, bottom: f32, n: i32, src: [f32; 2], wide: f32) {
        let n = n.clamp(0, 48) as f32;
        self.part([x, bottom - n], [src[0], src[1] + 48.0 - n], [wide, n]);
    }

    /// The charge and flow gauges, 7 apart, with their "enough" lights 56 above the bottom.
    fn power(&mut self, x: f32, bottom: f32, d: &[i32], src: [f32; 2], light: [f32; 2]) {
        let (charge, flow) = (slot(d, 0), slot(d, 1));
        self.gauge(x, bottom, charge_scaled(charge), src, 5.0);
        self.gauge(x + 7.0, bottom, flow * 48 / 32, src, 5.0);
        if charge > 600 {
            self.part([x + 1.0, bottom - 56.0], light, [3.0, 6.0]);
        }
        if flow == 32 {
            let light = [light[0] + 3.0, light[1]];
            self.part([x + 8.0, bottom - 56.0], light, [3.0, 6.0]);
        }
    }

    /// A paint colour's 4x4 swatch, or the `none` part of the texture for no colour.
    fn paint(&mut self, at: [f32; 2], color: i32, none: [f32; 2]) {
        let rgb = usize::try_from(color - 1)
            .ok()
            .and_then(|i| PAINT_COLORS.get(i));
        match rgb {
            Some(&rgb) => self.ops.push(Op::Fill {
                rect: [at[0], at[1], 4.0, 4.0],
                rgb,
            }),
            None => self.part(at, none, [4.0, 4.0]),
        }
    }

    fn text(&mut self, text: impl Into<String>, at: [f32; 2], rgb: u32, centered: bool) {
        self.ops.push(Op::Text {
            text: text.into(),
            at,
            rgb,
            shadow: rgb == WHITE,
            centered,
        });
    }

    fn titles(&mut self, title: &str, x: f32, inventory: [f32; 2]) {
        self.text(title, [x, 6.0], LABEL, false);
        self.text("Inventory", inventory, LABEL, false);
    }

    /// A vanilla button: the two ends of its wide sprite.
    fn button(&mut self, [x, y, w, h]: [f32; 4], label: &str) {
        let half = w / 2.0;
        for (from, to) in [(0.0, x), (200.0 - half, x + half)] {
            self.ops.push(Op::Sprite {
                name: VANILLA_BUTTON,
                src: [from, 0.0, half, h],
                dst: [to, y, half, h],
                rgb: WHITE,
            });
        }
        self.text(label, [x + half, y + 6.0], WHITE, true);
    }
}

fn slot(data: &[i32], i: usize) -> i32 {
    data.get(i).copied().unwrap_or(0)
}

/// `BluePowerEndpoint.getChargeScaled(48)`; the charge is in tenths of a volt.
fn charge_scaled(charge: i32) -> i32 {
    (48 * charge / 1000).min(48)
}

/// The six buttons of a counter row or the timer: left end and label.
fn row(labels: [&'static str; 6]) -> [(f32, &'static str); 6] {
    std::array::from_fn(|i| (10.0 + (208 * i / 6) as f32, labels[i]))
}

const BUTTON: [f32; 2] = [34.0, 20.0];
const TIMER_LABELS: [&str; 6] = ["-10s", "-1s", "-50ms", "+50ms", "+1s", "+10s"];
const TIMER_STEPS: [i64; 6] = [-200, -20, -1, 1, 20, 200];
const TIMER_Y: f32 = 50.0;
const COUNTER_LABELS: [&str; 6] = ["-25", "-5", "-1", "+1", "+5", "+25"];
const COUNTER_STEPS: [i64; 6] = [-25, -5, -1, 1, 5, 25];
/// Each counter row: its top, the setting it changes, and its caption.
const COUNTER_ROWS: [(f32, &str, &str); 3] = [
    (20.0, "max_count", "Maximum Count"),
    (55.0, "count_up", "Increment"),
    (90.0, "count_down", "Decrement"),
];
/// `TileLogicPointer.interval` before anyone sets it.
pub const DEFAULT_INTERVAL: i64 = 40;
const MIN_INTERVAL: i64 = 4;

/// The button of a row under `x`.
fn row_click(x: f32) -> Option<i32> {
    (0..6).find(|&i| {
        let left = (10 + 208 * i / 6) as f32;
        x >= left && x < left + BUTTON[0]
    })
}

/// A count that may pass 16 bits, over two data slots.
fn wide(value: i64) -> [i32; 2] {
    let v = value.clamp(0, i64::from(i32::MAX)) as i32;
    [i32::from(v as i16), i32::from((v >> 16) as i16)]
}

fn unwide(data: &[i32], i: usize) -> i32 {
    (slot(data, i) & 0xFFFF) | slot(data, i + 1) << 16
}

/// What screen `block` draws from its data slots. Empty for a block with none.
pub fn draw(block: &str, data: &[i32], game_time: i64) -> Vec<Op> {
    let at = |i| slot(data, i);
    let name = block.strip_prefix("rustpower_2:").unwrap_or_default();
    let low = [8.0, 72.0];
    let page = match name {
        "alloy_furnace" => {
            let mut p = Page::new("rustpower_2:gui/afurnacegui", [176.0, 166.0]);
            let (cook, burn, total) = (at(0), at(1), at(2));
            if burn > 0 {
                let l = (burn * 12 / total.max(1)).min(12) as f32;
                p.part([17.0, 37.0 - l], [176.0, 12.0 - l], [14.0, l + 2.0]);
            }
            let cooked = (cook * 24 / 200).min(24) as f32;
            p.part([107.0, 34.0], [176.0, 14.0], [cooked + 1.0, 16.0]);
            p.titles("Alloy Furnace", 60.0, low);
            p
        }
        "blulectric_furnace" | "blulectric_alloy_furnace" => {
            let alloy = name == "blulectric_alloy_furnace";
            let (texture, x, arrow) = if alloy {
                ("rustpower_2:gui/btafurnace", 19.0, 107.0)
            } else {
                ("rustpower_2:gui/btfurnace", 25.0, 89.0)
            };
            let mut p = Page::new(texture, [176.0, 166.0]);
            let cooked = (at(2) * 24 / 100).min(24) as f32;
            p.part([arrow, 34.0], [176.0, 0.0], [cooked + 1.0, 16.0]);
            p.power(x, 69.0, data, [176.0, 17.0], [181.0, 17.0]);
            if alloy {
                p.titles("Blulectric Alloy Furnace", 38.0, low);
            } else {
                p.titles("Blulectric Furnace", 48.0, low);
            }
            p
        }
        "battery_box" => {
            let mut p = Page::new("rustpower_2:gui/batbox", [176.0, 170.0]);
            let (charge, stored) = (at(0), at(2));
            p.gauge(71.0, 73.0, charge_scaled(charge), [176.0, 0.0], 5.0);
            if charge > 600 {
                p.part([72.0, 17.0], [197.0, 16.0], [3.0, 6.0]);
            }
            if charge > 900 && stored < 6000 {
                p.part([82.0, 37.0], [197.0, 0.0], [10.0, 8.0]);
            }
            if charge < 800 && stored > 0 {
                p.part([82.0, 55.0], [197.0, 8.0], [10.0, 8.0]);
            }
            p.gauge(98.0, 73.0, stored * 48 / 6000, [181.0, 0.0], 16.0);
            if stored >= 6000 {
                p.part([103.0, 17.0], [200.0, 16.0], [6.0, 6.0]);
            }
            p.titles("Battery Box", 60.0, [8.0, 76.0]);
            p
        }
        "charging_bench" => {
            let mut p = Page::new("rustpower_2:gui/charging", [176.0, 186.0]);
            let (charge, stored) = (at(0), at(2));
            p.gauge(21.0, 78.0, charge_scaled(charge), [176.0, 0.0], 5.0);
            if charge > 600 {
                p.part([22.0, 22.0], [197.0, 8.0], [3.0, 6.0]);
                if stored < 3000 {
                    p.part([32.0, 51.0], [197.0, 0.0], [10.0, 8.0]);
                }
            }
            p.gauge(48.0, 78.0, stored * 48 / 3000, [181.0, 0.0], 16.0);
            if stored >= 3000 {
                p.part([53.0, 22.0], [200.0, 8.0], [6.0, 6.0]);
            }
            p.titles("Charging Bench", 60.0, [8.0, 92.0]);
            p
        }
        "wind_turbine" => {
            let mut p = Page::new("rustpower_2:gui/windgui", [176.0, 167.0]);
            let wind = (at(2) * 48 / 13333).clamp(0, 48) as f32;
            p.part([55.0, 65.0 - wind], [176.0, 0.0], [5.0, 3.0]);
            p.titles("Wind Turbine", 60.0, [8.0, 73.0]);
            p
        }
        "seed_bag" => {
            // The original draws the game's own trap screen.
            let mut p = Page::new("gui/container/dispenser", [176.0, 167.0]);
            p.titles("Seed Bag", 65.0, [8.0, 75.0]);
            p
        }
        "canvas_bag" => {
            let mut p = Page::new("rustpower_2:gui/baggui", [176.0, 167.0]);
            p.titles("Canvas Bag", 8.0, [8.0, 75.0]);
            p
        }
        "buffer" | "buffer_chest" => {
            let mut p = Page::new("rustpower_2:gui/buffer", [176.0, 186.0]);
            p.titles("Buffer", 70.0, [8.0, 92.0]);
            p
        }
        "project_table" => {
            let mut p = Page::new("rustpower_2:gui/advbench", [176.0, 222.0]);
            if slot(data, 0) != 0 {
                p.part([18.0, 55.0], [176.0, 0.0], [14.0, 14.0]);
            }
            p.titles("Project Table", 60.0, [8.0, 128.0]);
            p
        }
        "deployer" | "ejector" | "relay" => {
            let mut p = Page::new("gui/container/dispenser", [176.0, 166.0]);
            let title = match name {
                "deployer" => "Deployer",
                "ejector" => "Ejector",
                _ => "Relay",
            };
            p.titles(title, 60.0, low);
            p
        }
        "filter" => {
            let mut p = Page::new("rustpower_2:gui/filter9", [176.0, 166.0]);
            p.paint([122.0, 59.0], at(3), [176.0, 0.0]);
            p.titles("Filter", 60.0, low);
            p
        }
        "item_detector" => {
            let mut p = Page::new("rustpower_2:gui/itemdet", [176.0, 166.0]);
            let mode = 14.0 * at(2) as f32;
            p.part([117.0, 54.0], [176.0, mode], [14.0, 14.0]);
            p.titles("Item Detector", 60.0, low);
            p
        }
        "retriever" => {
            let mut p = Page::new("rustpower_2:gui/retriever", [176.0, 166.0]);
            p.power(10.0, 69.0, data, [176.0, 0.0], [181.0, 0.0]);
            p.paint([122.0, 59.0], at(3), [187.0, 0.0]);
            let mode = 14.0 * at(2) as f32;
            p.part([45.0, 54.0], [211.0, mode], [14.0, 14.0]);
            if at(2) == 0 {
                let (x, y) = ((at(4) % 3) as f32, (at(4) / 3) as f32);
                let to = [60.0 + 18.0 * x, 15.0 + 18.0 * y];
                p.part(to, [191.0, 0.0], [20.0, 20.0]);
            }
            p.titles("Retriever", 65.0, low);
            p
        }
        "regulator" => {
            let mut p = Page::new("rustpower_2:gui/regulator", [211.0, 167.0]);
            p.paint([140.0, 60.0], at(3), [212.0, 0.0]);
            let mode = 14.0 * at(2) as f32;
            p.part([135.0, 19.0], [216.0, mode], [14.0, 14.0]);
            p.titles("Regulator", 79.0, [25.0, 74.0]);
            p
        }
        "manager" => {
            let mut p = Page::new("rustpower_2:gui/manager", [176.0, 186.0]);
            p.power(17.0, 76.0, data, [176.0, 0.0], [181.0, 0.0]);
            let mode = 14.0 * at(2) as f32;
            p.part([153.0, 37.0], [191.0, mode], [14.0, 14.0]);
            p.paint([158.0, 78.0], at(3), [187.0, 0.0]);
            p.text(at(4).to_string(), [160.0, 58.0], WHITE, true);
            p.titles("Manager", 68.0, [8.0, 92.0]);
            p
        }
        "sorting_machine" => {
            let mut p = Page::new("rustpower_2:gui/sortmachine", [176.0, 222.0]);
            let s = sorter_gui::SorterSettings::from_data(data.get(2..).unwrap_or_default());
            if s.mode < 2 {
                let x = 24.0 + 18.0 * at(13) as f32;
                p.part([x, 16.0], [176.0, 0.0], [20.0, 92.0]);
            }
            for (n, &color) in s.colors.iter().enumerate() {
                p.paint([32.0 + 18.0 * n as f32, 114.0], color, [187.0, 92.0]);
            }
            p.power(8.0, 68.0, data, [176.0, 92.0], [181.0, 92.0]);
            let row = |mode: i32| 14.0 * mode as f32;
            p.part([7.0, 73.0], [210.0, row(s.automode)], [14.0, 14.0]);
            p.part([7.0, 91.0], [196.0, row(s.mode)], [14.0, 14.0]);
            if matches!(s.mode, 4 | 6) {
                p.part([7.0, 109.0], [27.0, 109.0], [14.0, 14.0]);
                p.paint([12.0, 114.0], s.defcolor, [187.0, 92.0]);
            }
            p.titles("Sorting Machine", 50.0, [8.0, 128.0]);
            p
        }
        "assembler" => {
            let texture = if at(2) == 0 {
                "rustpower_2:gui/assembler"
            } else {
                "rustpower_2:gui/assembler2"
            };
            let mut p = Page::new(texture, [176.0, 195.0]);
            let mode = 14.0 * at(2) as f32;
            p.part([152.0, 37.0], [196.0, mode], [14.0, 14.0]);
            if at(2) == 0 {
                let [x, y] = template(at(3));
                p.part([x - 2.0, y - 2.0], [176.0, 0.0], [20.0, 20.0]);
                for i in (1..16).filter(|i| at(4) >> i & 1 != 0) {
                    p.part(template(i), [176.0, 20.0], [16.0, 16.0]);
                }
            }
            p.titles("Assembler", 65.0, [8.0, 101.0]);
            p
        }
        "timer" | "sequencer" | "state_cell" => {
            let mut p = Page::new("rustpower_2:gui/timersgui", [228.0, 82.0]);
            let seconds = f64::from(unwide(data, 0)) / 20.0;
            let text = format!("Timer Interval: {seconds:.3}s");
            p.text(text, [114.0, 10.0], WHITE, true);
            for (x, label) in row(TIMER_LABELS) {
                p.button([x, TIMER_Y, BUTTON[0], BUTTON[1]], label);
            }
            p
        }
        "counter" => {
            let mut p = Page::new("rustpower_2:gui/countergui", [228.0, 117.0]);
            for (n, (y, _, caption)) in COUNTER_ROWS.into_iter().enumerate() {
                let text = format!("{caption}: {}", unwide(data, 2 * n));
                p.text(text, [114.0, y - 10.0], WHITE, true);
                for (x, label) in row(COUNTER_LABELS) {
                    p.button([x, y, BUTTON[0], BUTTON[1]], label);
                }
            }
            p
        }
        "cpu" => cpu_page(data),
        "display" | "monitor" | "disk_drive" | "io_expander" if at(1) != 0 => bus_page(at(0)),
        "io_expander" | "disk_drive" | "sortron" => bus_page(at(0)),
        "display" | "monitor" => terminal_page(data, game_time),
        _ => return Vec::new(),
    };
    page.ops
}

/// Where the assembler's template slot `i` is.
fn template(i: i32) -> [f32; 2] {
    [
        8.0 + 18.0 * (i & 7) as f32,
        18.0 + 18.0 * (i >> 3 & 1) as f32,
    ]
}

fn cpu_page(data: &[i32]) -> Page {
    let mut p = Page::new("rustpower_2:gui/cpugui", [227.0, 145.0]);
    let [disk, console, bus, running] = std::array::from_fn(|i| slot(data, i));
    for (bits, x, y) in [
        (disk, 14.0, 57.0),
        (console, 118.0, 57.0),
        (bus, 118.0, 101.0),
    ] {
        for n in (0..8u8).filter(|n| bits >> n & 1 != 0) {
            // The two halves of a row have switches of their own colour.
            let from = [227.0 + 12.0 * f32::from(n >> 2), 0.0];
            p.part([x + 12.0 * f32::from(n), y], from, [12.0, 32.0]);
        }
    }
    let lamp = if running != 0 { 99.0 } else { 112.0 };
    p.part([102.0, lamp], [227.0, 32.0], [8.0, 8.0]);
    p.text(format!("Disk: {disk}"), [14.0, 47.0], WHITE, false);
    p.text(format!("Console: {console}"), [118.0, 47.0], WHITE, false);
    p.text(format!("ID: {bus}"), [118.0, 91.0], WHITE, false);
    p.text("START", [50.0, 99.0], WHITE, false);
    p.text("HALT", [50.0, 112.0], WHITE, false);
    p.text("RESET", [50.0, 125.0], WHITE, false);
    p
}

fn bus_page(address: i32) -> Page {
    let mut p = Page::new("rustpower_2:gui/idgui", [123.0, 81.0]);
    for n in (0..8u8).filter(|n| address >> n & 1 != 0) {
        let x = 16.0 + 12.0 * f32::from(n);
        p.part([x, 25.0], [123.0, 0.0], [8.0, 16.0]);
    }
    p.text(format!("ID: {address}"), [61.0, 60.0], WHITE, true);
    p.text("Set Bus Id", [32.0, 6.0], LABEL, false);
    p
}

fn terminal_page(data: &[i32], game_time: i64) -> Page {
    let mut p = Page::new("rustpower_2:gui/displaygui", [350.0, 230.0]);
    if data.is_empty() {
        return p;
    }
    let cells = panel::characters(data, game_time >> 2 & 1 != 0);
    for y in 0..ROWS {
        for x in 0..COLS {
            let c = cells[y * COLS + x];
            if c == b' ' {
                continue;
            }
            let (column, line) = (f32::from(c & 15), f32::from(c >> 4));
            p.ops.push(Op::Sprite {
                name: p.texture,
                src: [350.0 + 8.0 * column, 8.0 * line, 8.0, 8.0],
                dst: [15.0 + 4.0 * x as f32, 15.0 + 4.0 * y as f32, 4.0, 4.0],
                rgb: GREEN,
            });
        }
    }
    p
}

/// Buttons no other module names.
const MANAGER_MODE: i32 = 1;
const MANAGER_PRIORITY: i32 = 3;
const MANAGER_COLOR: i32 = 5;
const ASSEMBLER_MODE: i32 = 1;
/// Skip or use template slot `n`: `ASSEMBLER_SKIP + n`.
const ASSEMBLER_SKIP: i32 = 16;

/// The menu button under `at` on screen `block`.
pub fn click(block: &str, data: &[i32], at: [f32; 2], right: bool) -> Option<i32> {
    let [x, y] = at;
    let back = i32::from(right);
    match block.strip_prefix("rustpower_2:")? {
        "filter" => simple_gui::filter_click(at, right),
        "item_detector" => simple_gui::detector_click(at, right),
        "retriever" => logistics_gui::retriever_click(at, right),
        "regulator" => logistics_gui::regulator_click(at, right),
        "sorting_machine" => sorter_gui::click(at, right, slot(data, 2)),
        "manager" if (154.0..=165.0).contains(&x) => {
            let button = match y {
                38.0..=50.0 => MANAGER_MODE,
                56.0..=68.0 => MANAGER_PRIORITY,
                74.0..=86.0 => MANAGER_COLOR,
                _ => return None,
            };
            Some(button + back)
        }
        "assembler" if (152.0..=166.0).contains(&x) && (37.0..=51.0).contains(&y) => {
            Some(ASSEMBLER_MODE + back)
        }
        "timer" | "sequencer" | "state_cell" => {
            let on = (TIMER_Y..TIMER_Y + BUTTON[1]).contains(&y);
            row_click(x).filter(|_| on)
        }
        "counter" => {
            let line = COUNTER_ROWS
                .iter()
                .position(|r| y >= r.0 && y < r.0 + BUTTON[1])?;
            row_click(x).map(|n| n + 6 * line as i32)
        }
        "project_table" if slot(data, 0) != 0 => {
            let [left, top, right, bottom] = project_table::PLAN_BUTTON;
            let on = (left..=right).contains(&x) && (top..=bottom).contains(&y);
            on.then_some(project_table::EVENT_WRITE_PLAN)
        }
        "cpu" => panel::cpu_click(at),
        "io_expander" | "disk_drive" | "sortron" => panel::bus_click(at),
        "display" | "monitor" if slot(data, 1) != 0 => panel::bus_click(at),
        _ => None,
    }
}

/// The assembler's template slots react to an empty hand themselves: the button for the slot
/// under `at`, which has to be empty.
pub fn template_click(block: &str, data: &[i32], [x, y]: [f32; 2]) -> Option<i32> {
    if block != "rustpower_2:assembler" || slot(data, 2) != 0 {
        return None;
    }
    (1..16)
        .find(|&i| {
            let [left, top] = template(i);
            x >= left && x < left + 16.0 && y >= top && y < top + 16.0
        })
        .map(|i| ASSEMBLER_SKIP + i)
}

fn number(nbt: &Nbt, key: &str) -> Option<i64> {
    let text = nbt.get(key)?;
    let whole = text.parse().ok();
    whole.or_else(|| text.parse::<f64>().ok().map(|v| v as i64))
}

fn setting(nbt: &Nbt, key: &str) -> i32 {
    number(nbt, key).unwrap_or(0) as i32
}

fn set(nbt: &mut Nbt, key: &str, value: impl ToString) {
    nbt.insert(key.into(), value.to_string());
}

/// The assembler's skipped templates: all but the first until a template is set
/// (`TileAssemble.skipSlots`). A slot holding a template is never skipped by default.
pub fn skipped(nbt: &Nbt, filled: impl Fn(usize) -> bool) -> u16 {
    let chosen = number(nbt, "skip").unwrap_or(0xFFFE) as u16;
    // Slots that held nothing when last looked at and do now are in use again.
    let known = number(nbt, "templates").unwrap_or(0) as u16;
    (0..16)
        .filter(|&i| filled(i) && known >> i & 1 == 0)
        .fold(chosen, |m, i| m & !(1 << i))
}

/// Remembers what `skipped` found.
pub fn keep_skipped(nbt: &mut Nbt, filled: impl Fn(usize) -> bool) -> u16 {
    let skip = skipped(nbt, &filled);
    let now = (0..16).filter(|&i| filled(i)).fold(0u16, |m, i| m | 1 << i);
    set(nbt, "skip", skip);
    set(nbt, "templates", now);
    skip
}

fn sorter(nbt: &Nbt) -> sorter_gui::SorterSettings {
    sorter_gui::SorterSettings {
        mode: setting(nbt, "mode"),
        automode: setting(nbt, "amode"),
        defcolor: setting(nbt, "defc"),
        colors: std::array::from_fn(|i| setting(nbt, &format!("col_{i}"))),
    }
}

/// Button `id` pressed on `block`: changes its settings in `nbt`. `filled` says which of its
/// slots hold something.
pub fn press(block: &str, nbt: &mut Nbt, id: i32, filled: impl Fn(usize) -> bool) {
    let step = |id: i32, first: i32| if id == first { 1 } else { -1 };
    match block.strip_prefix("rustpower_2:").unwrap_or_default() {
        "filter" => {
            let color = simple_gui::filter_apply(setting(nbt, "color"), id);
            set(nbt, "color", color);
        }
        "item_detector" => {
            let mode = simple_gui::detector_apply(setting(nbt, "mode"), id);
            set(nbt, "mode", mode);
        }
        "retriever" | "regulator" => {
            let (color, mode) =
                logistics_gui::apply_button(setting(nbt, "color"), setting(nbt, "mode"), id);
            set(nbt, "color", color);
            set(nbt, "mode", mode);
        }
        "sorting_machine" => {
            let mut s = sorter(nbt);
            s.apply(id);
            set(nbt, "mode", s.mode);
            set(nbt, "amode", s.automode);
            set(nbt, "defc", s.defcolor);
            for (i, c) in s.colors.iter().enumerate() {
                set(nbt, &format!("col_{i}"), c);
            }
        }
        "manager" => {
            let (key, first, count) = match id {
                1 | 2 => ("mode", MANAGER_MODE, 2),
                3 | 4 => ("priority", MANAGER_PRIORITY, 10),
                5 | 6 => ("color", MANAGER_COLOR, 17),
                _ => return,
            };
            let value = (setting(nbt, key) + step(id, first)).rem_euclid(count);
            set(nbt, key, value);
        }
        "assembler" => match id {
            1 | 2 => {
                let mode = setting(nbt, "mode") ^ 1;
                set(nbt, "mode", mode);
            }
            _ => {
                let n = id - ASSEMBLER_SKIP;
                if (1..16).contains(&n) && setting(nbt, "mode") == 0 && !filled(n as usize) {
                    let skip = keep_skipped(nbt, &filled) ^ 1 << n;
                    set(nbt, "skip", skip);
                }
            }
        },
        "project_table" if id == project_table::EVENT_WRITE_PLAN => project_table::ask_plan(nbt),
        "timer" | "sequencer" | "state_cell" => {
            let by = usize::try_from(id).ok().and_then(|i| TIMER_STEPS.get(i));
            if let Some(by) = by {
                let now = number(nbt, "interval").unwrap_or(DEFAULT_INTERVAL);
                let next = (now + by).clamp(MIN_INTERVAL, i64::from(i32::MAX));
                set(nbt, "interval", next);
            }
        }
        "counter" => {
            let Ok(id) = usize::try_from(id) else { return };
            if let (Some(row), Some(by)) = (COUNTER_ROWS.get(id / 6), COUNTER_STEPS.get(id % 6)) {
                let now = counted(nbt, row.1);
                let next = (now + by).clamp(1, i64::from(i32::MAX));
                set(nbt, row.1, next);
            }
        }
        _ => {}
    }
}

/// A counter's setting, as `LogicStorageCounter` starts it.
fn counted(nbt: &Nbt, key: &str) -> i64 {
    number(nbt, key).unwrap_or(if key == "max_count" { 10 } else { 1 })
}

/// One tick of the flow gauge: the last 32 ticks' "at least 60 V" as bits
/// (`BluePowerEndpoint.iterate`).
pub fn track_flow(nbt: &mut Nbt) {
    let Some(volts) = nbt.get("voltage").and_then(|v| v.parse::<f64>().ok()) else {
        return;
    };
    let flow = setting(nbt, "flow") << 1 | i32::from(volts >= 60.0);
    if nbt.contains_key("flow") || flow != 0 {
        set(nbt, "flow", flow);
    }
}

/// The data slots of `block`'s screen, from its saved state: for most `[charge, flow, ...]`.
/// None for a block whose tick writes its own.
pub fn data(block: &str, nbt: &Nbt, filled: impl Fn(usize) -> bool) -> Option<Vec<i32>> {
    let volts = nbt.get("voltage").and_then(|v| v.parse::<f64>().ok());
    let charge = (volts.unwrap_or(0.0) * 10.0).clamp(0.0, 32767.0) as i32;
    let flow = setting(nbt, "flow").count_ones() as i32;
    let of = |keys: &[&str]| {
        let mut data = vec![charge, flow];
        data.extend(keys.iter().map(|k| setting(nbt, k)));
        Some(data)
    };
    match block.strip_prefix("rustpower_2:")? {
        "blulectric_furnace" | "blulectric_alloy_furnace" => of(&["cook"]),
        "battery_box" | "charging_bench" => of(&["stored"]),
        // The address the sortron starts with is 4.
        "sortron" => Some(vec![number(nbt, "rbaddr").unwrap_or(4) as i32]),
        "wind_turbine" => of(&["wind"]),
        "item_detector" => of(&["mode"]),
        "filter" | "regulator" => of(&["mode", "color"]),
        "retriever" => of(&["mode", "color", "select"]),
        "manager" => of(&["mode", "color", "priority"]),
        "sorting_machine" => {
            let mut data = vec![charge, flow];
            data.extend(sorter(nbt).to_data());
            data.push(setting(nbt, "coln"));
            Some(data)
        }
        "assembler" => {
            let skip = skipped(nbt, filled) as i16;
            Some(vec![
                charge,
                flow,
                setting(nbt, "mode"),
                setting(nbt, "select"),
                i32::from(skip),
            ])
        }
        "timer" | "sequencer" | "state_cell" => {
            Some(wide(number(nbt, "interval").unwrap_or(DEFAULT_INTERVAL)).into())
        }
        "counter" => Some(
            COUNTER_ROWS
                .iter()
                .flat_map(|r| wide(counted(nbt, r.1)))
                .collect(),
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: fn(usize) -> bool = |_| false;

    /// Clicks `at` and presses what is there, as the engine carries it to the server.
    fn use_screen(block: &str, nbt: &mut Nbt, at: [f32; 2], right: bool) -> Vec<i32> {
        let shown = data(block, nbt, EMPTY).unwrap();
        let id = click(block, &shown, at, right).expect("a button there");
        press(block, nbt, id, EMPTY);
        data(block, nbt, EMPTY).unwrap()
    }

    fn texts(ops: &[Op]) -> Vec<&str> {
        ops.iter()
            .filter_map(|op| match op {
                Op::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_timer_starts_at_two_seconds_and_steps() {
        let (block, mut nbt) = ("rustpower_2:timer", Nbt::new());
        let shown = data(block, &nbt, EMPTY).unwrap();
        assert_eq!(texts(&draw(block, &shown, 0))[0], "Timer Interval: 2.000s");
        let shown = use_screen(block, &mut nbt, [120.0, 60.0], false);
        assert_eq!(texts(&draw(block, &shown, 0))[0], "Timer Interval: 2.050s");
        // Ten seconds less stops at the shortest interval.
        let shown = use_screen(block, &mut nbt, [12.0, 60.0], false);
        assert_eq!(texts(&draw(block, &shown, 0))[0], "Timer Interval: 0.200s");
        // Past what one data slot holds.
        nbt.insert("interval".into(), "70000".into());
        let shown = data(block, &nbt, EMPTY).unwrap();
        assert!(shown.iter().all(|&v| i16::try_from(v).is_ok()));
        assert_eq!(
            texts(&draw(block, &shown, 0))[0],
            "Timer Interval: 3500.000s"
        );
        assert_eq!(click(block, &shown, [120.0, 40.0], false), None);
    }

    #[test]
    fn a_counters_three_rows_step_apart() {
        let (block, mut nbt) = ("rustpower_2:counter", Nbt::new());
        use_screen(block, &mut nbt, [200.0, 30.0], false);
        use_screen(block, &mut nbt, [160.0, 60.0], false);
        let shown = use_screen(block, &mut nbt, [12.0, 95.0], false);
        let ops = draw(block, &shown, 0);
        let lines = texts(&ops);
        assert_eq!(lines[0], "Maximum Count: 35");
        assert!(lines.contains(&"Increment: 6"));
        assert!(lines.contains(&"Decrement: 1"));
    }

    #[test]
    fn machine_settings_cycle_both_ways() {
        let mut nbt = Nbt::new();
        let shown = use_screen("rustpower_2:filter", &mut nbt, [120.0, 60.0], true);
        assert_eq!(shown[3], 16);
        let shown = use_screen("rustpower_2:manager", &mut nbt, [160.0, 60.0], true);
        assert_eq!(shown[4], 9);
        let shown = use_screen("rustpower_2:manager", &mut nbt, [160.0, 40.0], false);
        assert_eq!(shown[2], 1);
        let mut nbt = Nbt::new();
        let shown = use_screen("rustpower_2:sorting_machine", &mut nbt, [10.0, 95.0], false);
        assert_eq!(shown[2], 1);
        let shown = use_screen(
            "rustpower_2:sorting_machine",
            &mut nbt,
            [30.0, 115.0],
            false,
        );
        assert_eq!(shown[5], 1);
        let ops = draw("rustpower_2:sorting_machine", &shown, 0);
        assert!(ops.contains(&Op::Fill {
            rect: [32.0, 114.0, 4.0, 4.0],
            rgb: PAINT_COLORS[0],
        }));
    }

    #[test]
    fn the_sorter_reads_the_settings_the_screen_wrote() {
        use crate::machines::sorter::TileSorter;
        let mut nbt = Nbt::new();
        for at in [[10.0, 95.0], [10.0, 80.0], [30.0, 115.0]] {
            use_screen("rustpower_2:sorting_machine", &mut nbt, at, false);
        }
        let t = TileSorter::from_nbt(&nbt);
        assert_eq!((t.mode, t.automode, t.colors[0]), (1, 1, 1));
    }

    #[test]
    fn assembler_templates_skip_until_filled() {
        let block = "rustpower_2:assembler";
        let mut nbt = Nbt::new();
        assert_eq!(skipped(&nbt, EMPTY), 0xFFFE);
        // A template put in slot 2 is used; one put in slot 3 after that too.
        assert_eq!(keep_skipped(&mut nbt, |i| i == 2), 0xFFFA);
        assert_eq!(keep_skipped(&mut nbt, |i| i == 2 || i == 3), 0xFFF2);
        // An empty slot clicked with an empty hand is a pause.
        let shown = data(block, &nbt, EMPTY).unwrap();
        let id = template_click(block, &shown, [28.0, 20.0]).unwrap();
        press(block, &mut nbt, id, EMPTY);
        assert_eq!(skipped(&nbt, EMPTY), 0xFFF0);
        assert_eq!(template_click(block, &shown, [10.0, 20.0]), None);
    }

    #[test]
    fn power_gauges_fill_with_charge_and_flow() {
        let mut nbt = Nbt::from([("voltage".into(), "100.0".into())]);
        for _ in 0..32 {
            track_flow(&mut nbt);
        }
        let shown = data("rustpower_2:retriever", &nbt, EMPTY).unwrap();
        assert_eq!(shown[..2], [1000, 32]);
        let ops = draw("rustpower_2:retriever", &shown, 0);
        let full = |x: f32| Op::Sprite {
            name: "rustpower_2:gui/retriever",
            src: [176.0, 0.0, 5.0, 48.0],
            dst: [x, 21.0, 5.0, 48.0],
            rgb: WHITE,
        };
        assert!(ops.contains(&full(10.0)) && ops.contains(&full(17.0)));
        nbt.insert("voltage".into(), "0".into());
        track_flow(&mut nbt);
        let shown = data("rustpower_2:retriever", &nbt, EMPTY).unwrap();
        assert_eq!(shown[..2], [0, 31]);
    }

    #[test]
    fn the_terminal_draws_its_characters_in_green() {
        let mut display = crate::control::display::Display::new();
        display.screen.fill(b' ');
        display.screen[81] = b'A';
        let device = crate::control::rig::Device::Display(Box::new(display));
        let shown = panel::device_data(&device, false);
        let ops = draw("rustpower_2:display", &shown, 0);
        assert!(ops.contains(&Op::Sprite {
            name: "rustpower_2:gui/displaygui",
            src: [358.0, 32.0, 8.0, 8.0],
            dst: [19.0, 19.0, 4.0, 4.0],
            rgb: GREEN,
        }));
    }

    #[test]
    fn every_texture_a_screen_uses_is_shipped() {
        for name in [
            "alloy_furnace",
            "blulectric_furnace",
            "blulectric_alloy_furnace",
            "battery_box",
            "charging_bench",
            "wind_turbine",
            "buffer",
            "project_table",
            "filter",
            "item_detector",
            "retriever",
            "regulator",
            "manager",
            "sorting_machine",
            "assembler",
            "timer",
            "counter",
            "cpu",
            "display",
            "disk_drive",
            "io_expander",
            "sortron",
        ] {
            let ops = draw(&format!("rustpower_2:{name}"), &[0, 0, 1], 0);
            assert!(!ops.is_empty(), "{name} draws nothing");
            for op in &ops {
                let Op::Sprite { name, .. } = op else {
                    continue;
                };
                if let Some(file) = name.strip_prefix("rustpower_2:") {
                    let path = format!(
                        "{}/content/assets/rustpower_2/textures/{file}.png",
                        env!("CARGO_MANIFEST_DIR")
                    );
                    assert!(std::path::Path::new(&path).is_file(), "{path}");
                }
            }
        }
    }
}
