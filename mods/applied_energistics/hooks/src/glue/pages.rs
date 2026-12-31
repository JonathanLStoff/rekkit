//! The screens on the client: what is drawn beside the slots, the buttons, and what is typed.

use super::layout::{
    BACKSPACE, BEGIN, Button, FULL, Face, MODE, ORDER, REDSTONE, SCROLL, SORT, TYPED, VIEW,
    buttons, field, layout, rows,
};
use super::{id, name_of, windows};
use mod_api::*;
use rekkit_hooks::bridge;
use rekkit_hooks::page::{LABEL, Page};
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

const STATES: &str = "applied_energistics:gui/states";
/// The last cell of the sheet is the back of an icon.
const BACK: usize = 255;

/// The buttons pressed and characters typed since the last tick: a hook that draws or listens cannot send.
static SENT: Mutex<Vec<i32>> = Mutex::new(Vec::new());

fn send(button: i32) {
    let mut sent = SENT.lock().unwrap_or_else(PoisonError::into_inner);
    sent.push(button);
}

/// Our open menu: its name, and the numbers the server sent with it.
fn open(host: &dyn ClientHost) -> Option<(String, HashMap<String, String>)> {
    let menu = host.screen_menu()?;
    let kind = menu.kind(host)??;
    let name = name_of(&kind)?.to_string();
    let last = layout(&name).slots.len();
    let stack = menu.slot(host, last)??;
    Some((name, bridge::custom_data(&stack)))
}

pub fn tick(host: &mut dyn ClientHost) {
    let sent = std::mem::take(&mut *SENT.lock().unwrap_or_else(PoisonError::into_inner));
    if sent.is_empty() || open(host).is_none() {
        return;
    }
    if let Some(menu) = host.screen_menu() {
        for button in sent {
            menu.click_button(host, button);
        }
    }
}

/// A key while a screen with a text is open; true: it goes nowhere else.
pub fn key(host: &dyn ClientHost, key: &str) -> bool {
    let Some((menu, _)) = open(host) else {
        return false;
    };
    if field(&menu).is_none() || key == "key.keyboard.escape" {
        return false;
    }
    match key {
        "key.keyboard.backspace" => send(TYPED + BACKSPACE as i32),
        "key.keyboard.enter" if menu == "crafting" => send(BEGIN),
        _ => {}
    }
    true
}

pub fn typed(host: &dyn ClientHost, c: char) -> bool {
    let types = open(host).is_some_and(|(menu, _)| field(&menu).is_some());
    if types && !c.is_control() {
        send(TYPED + c as i32);
    }
    types
}

pub fn scroll(host: &dyn ClientHost, by: f64) -> bool {
    let Some((menu, numbers)) = open(host) else {
        return false;
    };
    if rows(&menu) == 0 {
        return false;
    }
    let get = |key: &str| numbers.get(key).and_then(|n| n.parse::<i32>().ok());
    let (at, most) = (get("scroll").unwrap_or(0), get("most").unwrap_or(0));
    send(SCROLL + (at - by.signum() as i32).clamp(0, most));
    true
}

/// `AppEngRenderItem`: how many, in small letters.
fn amount(count: i64) -> Option<String> {
    Some(match count {
        0 => "Craft".into(),
        1 => return None,
        2..=9_999 => count.to_string(),
        10_000..=999_999 => format!("{}K", count / 1000),
        1_000_000..=999_999_999 => format!("{}M", count / 1_000_000),
        _ => format!("{}B", count / 1_000_000_000),
    })
}

fn counts(numbers: &HashMap<String, String>) -> Vec<(usize, i64)> {
    let all = numbers.get("counts").map_or("", String::as_str);
    all.split(',')
        .filter_map(|one| {
            let (slot, count) = one.split_once(':')?;
            Some((slot.parse().ok()?, count.parse().ok()?))
        })
        .collect()
}

/// The amounts over the items.
pub fn over(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let Some((_, numbers)) = open(host) else {
        return;
    };
    let boxes = host.screen_menu().and_then(|menu| menu.slot_boxes(host));
    let Some(boxes) = boxes else { return };
    for (slot, count) in counts(&numbers) {
        let Some(Some([x, y, ..])) = boxes.get(slot) else {
            continue;
        };
        if let Some(text) = amount(count) {
            let left = x + 15.0 - draw.text_width(&text) * 0.5;
            draw.text_scaled(&text, [left, y + 11.5], 0xFFFF_FFFF, true, 0.5);
        }
    }
}

/// `Items Stored: 12,345`, for more than the small letters tell.
pub fn tooltip(host: &dyn ClientHost, lines: &mut Vec<(Text, u32)>) {
    let Some((_, numbers)) = open(host) else {
        return;
    };
    let hovered = host.screen_menu().and_then(|menu| menu.hovered_slot(host));
    let count = counts(&numbers)
        .into_iter()
        .find(|(slot, count)| Some(*slot) == hovered && *count > 9_999);
    if let Some((_, count)) = count {
        let digits = count.to_string();
        let groups: Vec<&str> = digits
            .as_bytes()
            .rchunks(3)
            .rev()
            .filter_map(|group| std::str::from_utf8(group).ok())
            .collect();
        let line = format!("Items Stored: {}", groups.join(","));
        lines.push((Text::literal(&line), 0xFFAA_AAAA));
    }
}

/// The icon of a button in this state, and what it says.
fn icon(name: &str, id: i32, get: &dyn Fn(&str) -> usize) -> (usize, [&'static str; 2]) {
    let pick = |all: &[(usize, &'static str)], n: usize, title| {
        let (icon, text) = all[n.min(all.len() - 1)];
        (icon, [title, text])
    };
    match (id, name) {
        (SORT, _) => pick(
            &[
                (64, "Item name"),
                (65, "Number of items"),
                (66, "Priority / Cell Order"),
            ],
            get("sort"),
            "Sort By",
        ),
        (ORDER, _) => pick(
            &[
                (48, "Toggle sorting direction"),
                (49, "Toggle sorting direction"),
            ],
            get("order"),
            "Sort Order",
        ),
        (VIEW, _) => pick(
            &[
                (18, "Stored / Craftable"),
                (16, "Stored Items"),
                (19, "Craftable"),
            ],
            get("view"),
            "View",
        ),
        (REDSTONE, "emits") => pick(
            &[
                (1, "Emit when levels are above limit."),
                (0, "Emit when levels are below limit."),
            ],
            get("redstone"),
            "Redstone Mode",
        ),
        (REDSTONE, _) => pick(
            &[
                (3, "Always active"),
                (0, "Active without signal"),
                (1, "Active with signal"),
                (2, "Activate once per pulse"),
            ],
            get("redstone"),
            "Redstone Mode",
        ),
        (MODE, "direction") => pick(
            &[
                (50, "Transfer data to Network"),
                (51, "Transfer data to Storage Cell"),
            ],
            get("mode"),
            "Operation Mode",
        ),
        (MODE, _) => pick(
            &[
                (16, "Move single items"),
                (17, "Move stacks of items"),
                (18, "Move single items / craft"),
                (19, "Always craft items"),
            ],
            get("mode"),
            "Stack Mode",
        ),
        (FULL, _) => pick(
            &[
                (80, "Move to output when empty."),
                (81, "Move to output when work is done."),
                (82, "Move to output when full."),
            ],
            get("full"),
            "Operation Mode",
        ),
        _ => (BACK, ["", ""]),
    }
}

fn cell(page: &mut Page, icon: usize, at: [f32; 2]) {
    let part = [(icon % 16 * 16) as f32, (icon / 16 * 16) as f32, 16.0, 16.0];
    page.sprite(STATES, part, at, None);
}

fn labels(menu: &str, get: &dyn Fn(&str) -> String) -> Vec<(String, [f32; 2])> {
    let bus = if get("imports") == "1" {
        "ME Import Bus"
    } else {
        "ME Export Bus"
    };
    let one = |text: &str, x: f32, y: f32| (text.to_string(), [x, y]);
    let inventory = |y: f32| one("Inventory", 8.0, y);
    match menu {
        "terminal" => vec![one("ME Terminal", 8.0, 6.0), inventory(111.0)],
        "crafting_terminal" => vec![one("ME C-Terminal", 8.0, 6.0), inventory(138.0)],
        "chest" => vec![one("ME Chest", 8.0, 10.0), inventory(155.0)],
        "drive" => vec![one("ME Drive", 8.0, 6.0), inventory(106.0)],
        "controller" => {
            let message = get("message");
            let mut lines = message.split('\n');
            let first = lines.next().unwrap_or("");
            let mut all = vec![(format!("ME Controller{first}"), [8.0, 6.0])];
            all.extend(lines.map(|line| (line.to_string(), [11.0, 17.0])));
            all.push(inventory(103.0));
            all
        }
        "patterns" => vec![one("ME Pattern Provider", 8.0, 6.0), inventory(129.0)],
        "chamber" => vec![
            one("ME Molecular Assembler Chamber", 8.0, 6.0),
            (get("page"), [178.0, 56.0]),
            inventory(129.0),
        ],
        "interface" => vec![
            one("ME Interface", 8.0, 6.0),
            one("Export Config", 8.0, 23.0),
            one("Exported Items", 96.0, 23.0),
            one("Processing", 8.0, 73.0),
            inventory(103.0),
        ],
        "crafting" => vec![one("ME Crafting", 8.0, 6.0)],
        "monitor" => vec![
            one("ME Crafting Monitor", 8.0, 6.0),
            one("Currently Crafting", 8.0, 21.0),
            one("Missing Materials", 8.0, 89.0),
        ],
        "encoder" => vec![one("ME Pattern Encoder", 8.0, 6.0), inventory(73.0)],
        "preformatter" => vec![
            one("ME Preformatter", 8.0, 10.0),
            one("Name: ", 48.0, 30.0),
            inventory(155.0),
        ],
        "bus" => vec![one(bus, 8.0, 6.0), inventory(73.0)],
        "storage_bus" => vec![one("ME Storage Bus", 8.0, 6.0), inventory(126.0)],
        "io_port" => vec![one("ME IO Port", 8.0, 6.0), inventory(73.0)],
        "emitter" => vec![one("ME Level Emitter", 8.0, 6.0), inventory(73.0)],
        "wireless" => vec![one("ME Wireless Access Point", 8.0, 6.0), inventory(73.0)],
        "grinder" => vec![one("Quartz Grind Stone", 8.0, 6.0), inventory(73.0)],
        _ => vec![one("ME Storage Priority", 8.0, 6.0)],
    }
}

/// The blocks of the network on the controller's screen, five in a row.
fn parts(host: &dyn ClientHost, draw: &mut dyn DrawContext, origin: [f32; 2], parts: &str) {
    for (i, part) in parts.split(',').enumerate() {
        let Some((name, count)) = part.split_once(':') else {
            continue;
        };
        let count: u32 = count.parse().unwrap_or(0);
        let (column, row) = ((i % 5) as f32, (i / 5) as f32);
        let at = [
            origin[0] + column * 30.0 + 20.0,
            origin[1] + row * 18.0 + 25.0,
        ];
        let key = Identifier::parse(&id(name)).ok();
        let stack = key
            .and_then(|key| host.item_key(&key))
            .and_then(|key| ItemStack::new(key, 1));
        if let Some(stack) = stack {
            draw.item_stack(&stack, at, 16.0);
        }
        let text = if count >= 10_000 {
            format!("{}k", count / 1000)
        } else {
            count.to_string()
        };
        let left = at[0] - 1.0 - draw.text_width(&text) * 0.5;
        draw.text_scaled(&text, [left, at[1] + 6.0], 0xFF40_4040, false, 0.5);
    }
}

fn inside([x, y, w, h]: [f32; 4], [at_x, at_y]: [f32; 2]) -> bool {
    (x..x + w).contains(&at_x) && (y..y + h).contains(&at_y)
}

struct Pages;

pub fn register(r: &mut dyn Registrar) {
    for menu in windows::menus() {
        r.menu_part(&id(menu), Pages);
    }
}

#[mod_api::horizon_part]
impl MenuPart for Pages {
    /// Every click is the mod's own (`windows::clicked`); this only keeps the client from predicting one.
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place = false;
        }
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        windows::button(host, event.context.player, event.context.id);
    }

    fn menu_screen(&self, _: &dyn ClientHost, event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let layout = layout(name_of(event.menu)?);
        let mut slots: Vec<_> = layout.slots.iter().map(|(_, at)| Some(*at)).collect();
        // The numbers' slot, and an inventory that is not shown, are off the screen: the engine opens no screen
        // with a slot that has no place.
        slots.push(Some([-9999.0, -9999.0]));
        Some(Screen {
            width: layout.size[0],
            height: layout.size[1],
            slots,
            inventory_x: if layout.inventory.is_some() {
                8.0
            } else {
                -9999.0
            },
            inventory_y: layout.inventory.unwrap_or(-9999.0),
            own_labels: true,
            own_background: true,
            ..Screen::default()
        })
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let menu = name_of(event.menu)?;
        if rows(menu) > 0 && inside(bar(menu), event.at) {
            let (_, numbers) = open(host)?;
            let most = numbers.get("most")?.parse::<f32>().ok()?;
            let [_, y, _, h] = bar(menu);
            let row = most * (event.at[1] - y - 7.5) / (h - 15.0);
            return Some(SCROLL + row.round().clamp(0.0, most) as i32);
        }
        let all = buttons(menu);
        let pressed = all.iter().find(|(place, ..)| inside(*place, event.at));
        pressed.map(|(_, button, _)| *button)
    }

    fn menu_screen_tooltip(&self, host: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
        let Some((menu, numbers)) = open(host) else {
            return;
        };
        let get = |key: &str| number(&numbers, key);
        for (place, button, face) in buttons(&menu) {
            if let Face::Icon(name) = face
                && inside(place, event.at)
            {
                let (_, text) = icon(name, button, &get);
                event.lines.extend(text.map(String::from));
            }
        }
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let Some(menu) = name_of(event.menu) else {
            return;
        };
        let layout = layout(menu);
        let numbers = open(host).map(|(_, numbers)| numbers).unwrap_or_default();
        let text = |key: &str| numbers.get(key).cloned().unwrap_or_default();
        if let Some(list) = numbers.get("parts") {
            let mut page = Page::new(event.draw, event.origin, layout.texture, layout.size);
            write(&mut page, menu, &numbers, &text);
            parts(host, event.draw, event.origin, list);
            return;
        }
        let mut page = Page::new(event.draw, event.origin, layout.texture, layout.size);
        write(&mut page, menu, &numbers, &text);
    }
}

fn number(numbers: &HashMap<String, String>, key: &str) -> usize {
    numbers.get(key).and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// The scroll bar's box.
fn bar(menu: &str) -> [f32; 4] {
    [175.0, 18.0, 14.0, rows(menu) as f32 * 18.0]
}

fn write(
    page: &mut Page,
    menu: &str,
    numbers: &HashMap<String, String>,
    text: &dyn Fn(&str) -> String,
) {
    for (label, at) in labels(menu, text) {
        page.text(&label, at, LABEL);
    }
    let get = |key: &str| number(numbers, key);
    let all: Vec<Button> = buttons(menu);
    for (place, id, face) in all {
        match face {
            Face::Label(label) => page.button(place, label),
            Face::Icon(name) => {
                let at = [place[0], place[1]];
                cell(page, BACK, at);
                cell(page, icon(name, id, &get).0, at);
            }
        }
    }
    if let Some(([x, y, _, _], _)) = field(menu) {
        page.text(&format!("{}_", text("text")), [x, y], 0xFF_FFFF);
    }
    if matches!(menu, "terminal" | "crafting_terminal") {
        let [x, y, _, h] = bar(menu);
        let (at, most) = (get("scroll") as f32, get("most") as f32);
        let down = if most > 0.0 {
            (h - 17.0) * at / most
        } else {
            0.0
        };
        let grey = if most > 0.0 { 0xFFC6_C6C6 } else { 0xFF8B_8B8B };
        page.fill([x, y + down, 12.0, 15.0], 0xFF37_3737);
        page.fill([x, y + down, 11.0, 14.0], 0xFFFF_FFFF);
        page.fill([x + 1.0, y + 1.0 + down, 10.0, 13.0], grey);
    }
}
