//! Machine screens, their clicks and hover text, menu buttons and item tooltips.

use crate::Entity;
use crate::glue::{self, bridge};
use mod_api::{ClientHost, DrawContext, Flow, Identifier, ModBlockEntityView, Screen, Text};
use rp2::control::panel;
use rp2::control::rig::Device;
use rp2::gui::{self, Op};
use rp2::machine::project_table;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The canvas bag: its item, its menu and its screen share the id.
pub const CANVAS_BAG: &str = "rustpower_2:canvas_bag";

/// Screens the original shows without the player's inventory.
const OFF: f32 = -9999.0;

#[rustfmt::skip]
pub fn screen(block: &str) -> Option<Screen> {
    Some(match block {
        "rustpower_2:alloy_furnace" => {
            let mut slots: Vec<Option<[f32; 2]>> = vec![
                Some([48.0, 17.0]),
                Some([66.0, 17.0]),
                Some([84.0, 17.0]),
                Some([48.0, 35.0]),
                Some([66.0, 35.0]),
                Some([84.0, 35.0]),
                Some([48.0, 53.0]),
                Some([66.0, 53.0]),
                Some([84.0, 53.0]),
                Some([17.0, 42.0]),
                Some([141.0, 35.0]),
            ];
            slots.resize(27, None);
            Screen {
                width: 176.0,
                height: 166.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 84.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:blulectric_alloy_furnace" => {
            let mut slots: Vec<Option<[f32; 2]>> = vec![
                Some([48.0, 17.0]),
                Some([66.0, 17.0]),
                Some([84.0, 17.0]),
                Some([48.0, 35.0]),
                Some([66.0, 35.0]),
                Some([84.0, 35.0]),
                Some([48.0, 53.0]),
                Some([66.0, 53.0]),
                Some([84.0, 53.0]),
                Some([141.0, 35.0]),
            ];
            slots.resize(27, None);
            Screen {
                width: 176.0,
                height: 166.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 84.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:blulectric_furnace" => {
            // The furnace menu's fuel slot is not used: the result is its third.
            let slots = vec![Some([62.0, 35.0]), None, Some([126.0, 35.0])];
            Screen {
                width: 176.0,
                height: 166.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 84.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:project_table" => {
            let mut slots: Vec<Option<[f32; 2]>> = vec![
                Some([48.0, 18.0]),
                Some([66.0, 18.0]),
                Some([84.0, 18.0]),
                Some([48.0, 36.0]),
                Some([66.0, 36.0]),
                Some([84.0, 36.0]),
                Some([48.0, 54.0]),
                Some([66.0, 54.0]),
                Some([84.0, 54.0]),
                Some([17.0, 36.0]),
                Some([143.0, 36.0]),
                Some([8.0, 90.0]),
                Some([26.0, 90.0]),
                Some([44.0, 90.0]),
                Some([62.0, 90.0]),
                Some([80.0, 90.0]),
                Some([98.0, 90.0]),
                Some([116.0, 90.0]),
                Some([134.0, 90.0]),
                Some([152.0, 90.0]),
                Some([8.0, 108.0]),
                Some([26.0, 108.0]),
                Some([44.0, 108.0]),
                Some([62.0, 108.0]),
                Some([80.0, 108.0]),
                Some([98.0, 108.0]),
                Some([116.0, 108.0]),
                Some([134.0, 108.0]),
                Some([152.0, 108.0]),
            ];
            slots.resize(36, None);
            Screen {
                width: 176.0,
                height: 222.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 140.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        rp2::items::seed_bag::SEED_BAG_ID => Screen {
            width: 176.0,
            height: 167.0,
            slots: (0..9)
                .map(|i| Some([(62 + i % 3 * 18) as f32, (17 + i / 3 * 18) as f32]))
                .collect(),
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: true,
            ..Screen::default()
        },
        CANVAS_BAG => Screen {
            width: 176.0,
            height: 167.0,
            slots: (0..27)
                .map(|i| Some([(8 + i % 9 * 18) as f32, (18 + i / 9 * 18) as f32]))
                .collect(),
            inventory_x: 8.0,
            inventory_y: 86.0,
            own_labels: true,
            ..Screen::default()
        },
        "rustpower_2:buffer_chest" | "rustpower_2:buffer" => {
            let mut slots: Vec<Option<[f32; 2]>> = Vec::with_capacity(27);
            for x in [44.0, 62.0, 80.0, 98.0, 116.0] {
                for y in [18.0, 36.0, 54.0, 72.0] {
                    slots.push(Some([x, y]));
                }
            }
            slots.resize(27, None);
            Screen {
                width: 176.0,
                height: 186.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 104.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:manager" => {
            let mut slots: Vec<Option<[f32; 2]>> = Vec::with_capacity(27);
            for y in [18.0, 36.0, 54.0, 72.0] {
                for x in [44.0, 62.0, 80.0, 98.0, 116.0, 134.0] {
                    slots.push(Some([x, y]));
                }
            }
            slots.resize(27, None);
            Screen {
                width: 176.0,
                height: 186.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 104.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:charging_bench" => {
            let mut slots: Vec<Option<[f32; 2]>> = Vec::with_capacity(18);
            for y in [18.0, 36.0, 54.0, 72.0] {
                for x in [80.0, 98.0, 116.0, 134.0] {
                    slots.push(Some([x, y]));
                }
            }
            slots.resize(18, None);
            Screen {
                width: 176.0,
                height: 186.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 104.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:deployer"
        | "rustpower_2:filter"
        | "rustpower_2:item_detector"
        | "rustpower_2:retriever"
        | "rustpower_2:ejector"
        | "rustpower_2:relay" => {
            let slots = vec![
                Some([62.0, 17.0]),
                Some([80.0, 17.0]),
                Some([98.0, 17.0]),
                Some([62.0, 35.0]),
                Some([80.0, 35.0]),
                Some([98.0, 35.0]),
                Some([62.0, 53.0]),
                Some([80.0, 53.0]),
                Some([98.0, 53.0]),
            ];
            Screen {
                width: 176.0,
                height: 166.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 84.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:battery_box" => {
            let slots = vec![
                Some([120.0, 27.0]),
                Some([120.0, 55.0]),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
            ];
            Screen {
                width: 176.0,
                height: 170.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 88.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:wind_turbine" => {
            let mut slots: Vec<Option<[f32; 2]>> = vec![Some([80.0, 35.0])];
            slots.resize(9, None);
            Screen {
                width: 176.0,
                height: 167.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 85.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:regulator" => {
            let mut slots: Vec<Option<[f32; 2]>> = Vec::with_capacity(27);
            for y in [18.0, 36.0, 54.0] {
                for x in [8.0, 26.0, 44.0] {
                    slots.push(Some([x, y]));
                }
            }
            for y in [18.0, 36.0, 54.0] {
                for x in [80.0, 98.0, 116.0] {
                    slots.push(Some([x, y]));
                }
            }
            for y in [18.0, 36.0, 54.0] {
                for x in [152.0, 170.0, 188.0] {
                    slots.push(Some([x, y]));
                }
            }
            Screen {
                width: 211.0,
                height: 167.0,
                slots,
                inventory_x: 25.0,
                inventory_y: 85.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:assembler" => {
            let mut slots: Vec<Option<[f32; 2]>> = Vec::with_capacity(36);
            for y in [18.0, 36.0] {
                for x in [8.0, 26.0, 44.0, 62.0, 80.0, 98.0, 116.0, 134.0] {
                    slots.push(Some([x, y]));
                }
            }
            for y in [63.0, 81.0] {
                for x in [8.0, 26.0, 44.0, 62.0, 80.0, 98.0, 116.0, 134.0, 152.0] {
                    slots.push(Some([x, y]));
                }
            }
            slots.resize(36, None);
            Screen {
                width: 176.0,
                height: 195.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 113.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:sorting_machine" => {
            let mut slots: Vec<Option<[f32; 2]>> = Vec::with_capacity(45);
            for y in [18.0, 36.0, 54.0, 72.0, 90.0] {
                for x in [26.0, 44.0, 62.0, 80.0, 98.0, 116.0, 134.0, 152.0] {
                    slots.push(Some([x, y]));
                }
            }
            slots.resize(45, None);
            Screen {
                width: 176.0,
                height: 222.0,
                slots,
                inventory_x: 8.0,
                inventory_y: 140.0,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:timer" | "rustpower_2:sequencer" | "rustpower_2:state_cell" => {
            Screen {
                width: 228.0,
                height: 82.0,
                slots: Vec::new(),
                inventory_x: OFF,
                inventory_y: OFF,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:counter" => {
            Screen {
                width: 228.0,
                height: 117.0,
                slots: Vec::new(),
                inventory_x: OFF,
                inventory_y: OFF,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:display" | "rustpower_2:monitor" => {
            Screen {
                width: 350.0,
                height: 230.0,
                slots: Vec::new(),
                inventory_x: OFF,
                inventory_y: OFF,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:cpu" => {
            Screen {
                width: 227.0,
                height: 145.0,
                slots: Vec::new(),
                inventory_x: OFF,
                inventory_y: OFF,
                own_labels: true,
                ..Screen::default()
            }
        }
        "rustpower_2:disk_drive" | "rustpower_2:io_expander" | "rustpower_2:sortron" => {
            Screen {
                width: 123.0,
                height: 81.0,
                slots: Vec::new(),
                inventory_x: OFF,
                inventory_y: OFF,
                own_labels: true,
                ..Screen::default()
            }
        }
        _ => return None,
    }
    )
}

pub fn hover(block: &str, data: &[i32], at: [f32; 2], lines: &mut Vec<String>) {
    let gauges = (60.0..=114.0).contains(&at[0]) && (20.0..=73.0).contains(&at[1]);
    if block == "rustpower_2:battery_box" && gauges {
        let charge = data.first().copied().unwrap_or(0);
        let stored = data.get(2).copied().unwrap_or(0);
        lines.push(format!("Stored: {stored} / 6000"));
        lines.push(format!("Voltage: {}.{} V", charge / 10, charge % 10));
    }
}

#[rustfmt::skip]
pub fn item_lines(id: &str, lines: &mut Vec<(Text, u32)>) {
    match id {
        "rustpower_2:voltmeter" => {
            lines.push((
                Text::literal("Measures Blutricity voltage and charge"),
                0xAAAAAA,
            ));
        }
        "rustpower_2:canvas_bag" => {
            lines.push((
                Text::literal("27-slot portable canvas storage bag"),
                0xAAAAAA,
            ));
        }
        "rustpower_2:battery_powered" => {
            lines.push((
                Text::literal("Stored Energy: 1000 / 1000 EU (100V)"),
                0x55FF55,
            ));
        }
        "rustpower_2:battery_empty" => {
            lines.push((Text::literal("Stored Energy: 0 / 1000 EU"), 0x888888));
        }
        "rustpower_2:wood_sickle"
        | "rustpower_2:stone_sickle"
        | "rustpower_2:sickle"
        | "rustpower_2:diamond_sickle"
        | "rustpower_2:gold_sickle"
        | "rustpower_2:ruby_sickle"
        | "rustpower_2:green_sapphire_sickle"
        | "rustpower_2:sapphire_sickle" => {
            lines.push((
                Text::literal("Reaps crops and leaves in a 3x3x3 area"),
                0xAAAAAA,
            ));
        }
        "rustpower_2:athame" => {
            lines.push((Text::literal("+25 Damage vs Endermen"), 0xFFAA00));
        }
        _ => {}
    }
}

/// The mod screen last drawn: its block, its data slots, and where it stood.
struct Shown {
    pos: Option<[i32; 3]>,
    block: String,
    data: Vec<i32>,
}

/// The client's side of the screens. The input hooks only read the game, so what they press
/// waits here for the next client tick.
#[derive(Default)]
pub struct Input {
    shown: Mutex<Option<Shown>>,
    presses: Mutex<Vec<i32>>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Input {
    pub fn drawn(&self, pos: Option<[i32; 3]>, block: &str, data: &[i32]) {
        *locked(&self.shown) = Some(Shown {
            pos,
            block: block.into(),
            data: data.to_vec(),
        });
    }

    /// `f` on the mod screen that is open now.
    fn open<R>(&self, host: &dyn ClientHost, f: impl FnOnce(&Shown) -> R) -> Option<R> {
        host.screen_menu()?;
        let pos = host.screen_pos();
        let shown = locked(&self.shown);
        shown.as_ref().filter(|s| s.pos == pos).map(f)
    }

    fn terminal(&self, host: &dyn ClientHost) -> bool {
        self.open(host, |s| {
            matches!(
                s.block.as_str(),
                "rustpower_2:display" | "rustpower_2:monitor"
            ) && s.data.get(1).is_none_or(|&bus| bus == 0)
        })
        .unwrap_or(false)
    }

    fn press(&self, id: i32) {
        locked(&self.presses).push(id);
    }

    /// A left press with an empty cursor: the assembler's empty template slots, or with `shift`
    /// the project table's result.
    pub fn mouse(
        &self,
        host: &dyn ClientHost,
        rect: [f32; 4],
        mouse: [f32; 2],
        button: i32,
        shift: bool,
    ) -> Flow {
        let empty = || {
            let menu = host.screen_menu()?;
            menu.carried(host).map(|stack| stack.is_none())
        };
        if button != 0 || empty() != Some(true) {
            return Flow::Continue;
        }
        let at = [mouse[0] - rect[0], mouse[1] - rect[1]];
        let table = self.open(host, |s| s.block == project_table::BLOCK_ID) == Some(true);
        if shift && table && project_table::on_result(at) {
            self.press(project_table::EVENT_CRAFT_MANY);
            return Flow::Cancel;
        }
        let id = self.open(host, |s| gui::template_click(&s.block, &s.data, at));
        if let Some(Some(id)) = id {
            self.press(id);
        }
        Flow::Continue
    }

    /// A key at the terminal: every key but Escape is the computer's.
    pub fn key(&self, host: &dyn ClientHost, key: &str, modifiers: u32) -> Flow {
        if key == "key.keyboard.escape" || !self.terminal(host) {
            return Flow::Continue;
        }
        let (shift, control) = (modifiers & 1 != 0, modifiers & 2 != 0);
        if let Some(byte) = panel::key_byte(key, shift, control) {
            self.press(panel::KEY + i32::from(byte));
        }
        Flow::Cancel
    }

    /// A character typed at the terminal; control and a letter came as a key.
    pub fn typed(&self, host: &dyn ClientHost, c: char, modifiers: u32) -> Flow {
        if !self.terminal(host) {
            return Flow::Continue;
        }
        let byte = panel::char_byte(c).filter(|b| (32..127).contains(b) && modifiers & 2 == 0);
        if let Some(byte) = byte {
            self.press(panel::KEY + i32::from(byte));
        }
        Flow::Cancel
    }

    /// Sends what was pressed since the last tick, in order.
    pub fn send(&self, host: &mut dyn ClientHost) {
        let presses = std::mem::take(&mut *locked(&self.presses));
        if presses.is_empty() {
            return;
        }
        if let Some(menu) = host.screen_menu() {
            for id in presses {
                menu.click_button(host, id);
            }
        }
    }
}

pub fn draw(draw: &mut dyn DrawContext, block: &str, data: &[i32], origin: [f32; 2], time: i64) {
    let [ox, oy] = origin;
    for op in gui::draw(block, data, time) {
        match op {
            Op::Sprite {
                name,
                src,
                dst,
                rgb,
            } => {
                let dst = [ox + dst[0], oy + dst[1], dst[2], dst[3]];
                // This version names vanilla's sprites without their folder.
                let name = name.strip_prefix("gui/sprites/").unwrap_or(name);
                draw.sprite(name, src, dst, Some(0xFF00_0000 | rgb));
            }
            Op::Fill { rect, rgb } => {
                let rect = [ox + rect[0], oy + rect[1], rect[2], rect[3]];
                draw.fill(rect, 0xFF00_0000 | rgb);
            }
            Op::Text {
                text,
                at,
                rgb,
                shadow,
                centered,
            } => {
                let left = if centered {
                    (draw.text_width(&text) / 2.0).floor()
                } else {
                    0.0
                };
                let at = [ox + at[0] - left, oy + at[1]];
                draw.text(&text, at, 0xFF00_0000 | rgb, shadow);
            }
        }
    }
}

/// Draws what the plan in the open project table wants, over its empty cells.
pub fn ghosts(host: &dyn ClientHost, draw: &mut dyn DrawContext, origin: [f32; 2]) {
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let items: Vec<_> = (0..project_table::CONTAINER_SLOTS)
        .map(|i| {
            let s = menu.slot(host, i).flatten()?;
            Some(bridge::stack(&crate::game::seen(host, &s)))
        })
        .collect();
    let Some(plan) = glue::table::plan_of(&items) else {
        return;
    };
    for ghost in project_table::ghosts(&items, plan) {
        let [x, y] = [origin[0] + ghost.at[0], origin[1] + ghost.at[1]];
        let key = Identifier::parse(&ghost.item.item_id).ok();
        let key = key.and_then(|id| host.item_key(&id));
        let stack = key.and_then(|key| crate::game::build(key, &bridge::engine_stack(&ghost.item)));
        if let Some(stack) = stack {
            draw.item_stack(&stack, [x, y], 16.0);
            draw.fill([x, y, 16.0, 16.0], ghost.veil);
        }
    }
}

/// Button `id` of a machine's screen, on the server.
pub fn button(entity: &mut ModBlockEntityView, id: i32) {
    let block = entity.id().to_string();
    let filled: Vec<bool> = entity.items.iter().map(Option::is_some).collect();
    let before = bridge::nbt(&entity.nbt);
    let mut after = before.clone();
    if Device::is(&block) {
        if let Some(mut device) = Device::load(&block, &before)
            && panel::press(&mut device, id)
        {
            device.save(&mut after);
            // What is on a disk stays with the disk.
            after.retain(|k, _| !k.starts_with("disk"));
        }
    } else {
        gui::press(&block, &mut after, id, |i| {
            filled.get(i).copied().unwrap_or(false)
        });
    }
    bridge::write(&before, &after, &mut entity.nbt);
}

/// After a block's tick: its gauges' history and the data slots its screen shows.
pub fn sync(entity: &mut Entity) {
    let block = entity.id().to_string();
    let filled: Vec<bool> = entity.items.iter().map(Option::is_some).collect();
    let filled = |i: usize| filled.get(i).copied().unwrap_or(false);
    let before = bridge::nbt(&entity.nbt);
    let mut after = before.clone();
    gui::track_flow(&mut after);
    if block == "rustpower_2:assembler" {
        gui::keep_skipped(&mut after, filled);
    }
    if before != after {
        bridge::write(&before, &after, &mut entity.nbt);
    }
    if let Some(data) = gui::data(&block, &after, filled).filter(|d| *d != entity.data) {
        entity.data = data;
    }
}
