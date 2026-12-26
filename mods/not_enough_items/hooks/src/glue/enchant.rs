//! The enchantment window (`GuiEnchantmentModifier`, `ContainerEnchantmentModifier`, `EnchantmentInputHandler`):
//! drawn over the open container, it lists the enchantments the held item takes and asks the server to change them.
//! shortcut: the window works on the item in the player's hand (no container slot is read), and its slot shows that item.
//! shortcut: the rows and buttons are flat fills and text, not enchant.png's art; the enchantment names are the ids in words.
//! shortcut: the lock starts on and is kept for this session only, not in the config file (its default is not read).

use super::{buttons, net, state};
use mod_api::*;
use nei::NAMESPACE;
use nei::cheat::{self, Feature};
use nei::enchant::{self, Row, State};
use std::sync::{Mutex, OnceLock};

/// The window's frame in GUI pixels: the enchant table's size, placed at the centre.
const W: f32 = 176.0;
const H: f32 = 166.0;
/// The list: its left, top, row width and height, and the rows' height (the Java `relx`, `rely`, `cwidth`, `height`, `slotheight`).
const ROW_X: f32 = 60.0;
const ROW_Y: f32 = 14.0;
const ROW_W: f32 = 101.0;
const LIST_H: f32 = 57.0;
const ROW_H: f32 = 19.0;
const BAR_W: f32 = 7.0;
/// Buttons and the item slot, from the window's top left (the Java screen's buttons and the enchant table's slot).
const PREV: [f32; 4] = [10.0, 31.0, 12.0, 12.0];
const NEXT: [f32; 4] = [44.0, 31.0, 12.0, 12.0];
const LOCK: [f32; 4] = [8.0, 68.0, 50.0, 12.0];
const SLOT: [f32; 2] = [15.0, 47.0];

const PANEL: u32 = 0xff_c6_c6_c6;
const LABEL: u32 = 0xff_40_40_40;
const LEVEL_INK: u32 = 0xff_60_60_60;
const BUTTON: u32 = 0xff_8b_8b_8b;
const BUTTON_INK: u32 = 0xff_ff_ff_ff;
const TRACK: u32 = 0xff_55_55_55;
const THUMB: u32 = 0xff_b0_b0_b0;
const ROW_FREE: u32 = 0xff_8b_8b_8b;
const ROW_CONFLICT: u32 = 0xff_5a_5a_5a;
const ROW_ON: u32 = 0xff_3a_3a_3a;
const INK_FREE: u32 = 0xff_68_5e_4a;
const INK_CONFLICT: u32 = 0xff_40_7f_10;
const INK_ON: u32 = 0xff_ff_ff_80;

/// A level change for the held item: `id` at `level`, where 0 takes it off (the original's packet 22).
#[derive(PayloadCodec)]
pub struct Set {
    pub id: String,
    pub level: i32,
}

static SET: OnceLock<ToServer<Set>> = OnceLock::new();
/// Changes queued by row clicks, sent by `flush` on the client tick.
static QUEUE: Mutex<Vec<Set>> = Mutex::new(Vec::new());

/// The window's state. `grab` is the scrollbar drag: the mouse's y and the scroll position when it began.
struct Window {
    open: bool,
    level: u32,
    locked: bool,
    scroll: f32,
    grab: Option<(f32, f32)>,
}

static WINDOW: Mutex<Window> = Mutex::new(Window {
    open: false,
    level: enchant::LEVEL_START,
    locked: true,
    scroll: 0.0,
    grab: None,
});

fn win<R>(f: impl FnOnce(&mut Window) -> R) -> R {
    let mut guard = WINDOW
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    f(&mut guard)
}

/// Declares the window's key binding (`enchant`, X), beside the panel's keys.
pub fn register_keys(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new("enchant", "key.keyboard.x")
            .label("Enchantment")
            .category("key.categories.not_enough_items"),
    );
}

/// Declares the `Set` payload. The server checks the permission, the registry and the held item before it writes.
pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1");
    let set = view.play_to_server_typed::<Set>(
        PayloadId("not_enough_items:enchant".into()),
        |value, cx| {
            let (player, host) = net::admit(cx, Feature::Enchant)?;
            let slot = player.selected_slot(&*host).ok_or("no held item")? as u32;
            let held = player
                .inventory_slots(&*host)
                .unwrap_or_default()
                .into_iter()
                .find(|(s, _)| *s == slot)
                .filter(|(_, stack)| stack.count() > 0);
            let Some((index, stack)) = held else {
                return Err("nothing held".into());
            };
            if !host.enchantments().iter().any(|e| e.id == value.id) {
                return Err(format!("no such enchantment {}", value.id));
            }
            let level = enchant::server_level(value.level.max(0) as u32);
            let next = enchant::with_level(&stack.enchantments(), &value.id, level);
            let mut patch = stack
                .components()
                .map(|c| c.as_nbt().clone())
                .unwrap_or_default();
            if next.is_empty() {
                patch.remove(&"minecraft:enchantments".into());
            } else {
                let mut levels = Compound::default();
                for (id, lvl) in next {
                    levels.insert(id.as_str().into(), Tag::Int(lvl as i32));
                }
                patch.insert("minecraft:enchantments".into(), Tag::Compound(levels));
            }
            let mut stack = stack;
            stack.set_components(patch).map_err(|e| format!("{e:?}"))?;
            player
                .set_inventory_slot(host, index, Some(stack))
                .map(|_| ())
                .map_err(|e| format!("{e:?}"))
        },
    );
    let _ = SET.set(set);
}

/// Whether the player may open the window: the server granted `enchant` and the cheat mode shows it.
fn permitted(host: &dyn ClientHost) -> bool {
    let options = buttons::current(host);
    net::allowed(Feature::Enchant)
        && cheat::shows(&options, cheat::effective_mode(&options), Feature::Enchant)
}

/// The window's origin on the screen: centred in the GUI.
fn origin(window: [f32; 2]) -> [f32; 2] {
    [window[0] / 2.0 - W / 2.0, window[1] / 2.0 - H / 2.0]
}

fn at(origin: [f32; 2], r: [f32; 4]) -> [f32; 4] {
    [origin[0] + r[0], origin[1] + r[1], r[2], r[3]]
}

fn inside(rect: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= rect[0] && p[0] < rect[0] + rect[2] && p[1] >= rect[1] && p[1] < rect[1] + rect[3]
}

/// The scrollbar's thumb height (`getScrollBarHeight`): the list's share of the content, at least a fifteenth.
fn bar_h(count: usize) -> f32 {
    let content = ROW_H * count as f32;
    let h = (LIST_H / content * LIST_H).floor();
    h.clamp((LIST_H / 15.0).floor(), LIST_H)
}

fn bar_empty(count: usize) -> f32 {
    LIST_H - bar_h(count)
}

/// The scroll position (0 to 1) for a drag from `(start_y, start)` to `mouse_y` (`processScrollMouse`).
fn drag(start: f32, start_y: f32, mouse_y: f32, count: usize) -> f32 {
    (start + (mouse_y - start_y) / bar_empty(count).max(1.0)).clamp(0.0, 1.0)
}

/// The held stack and its rows (`updateEnchantmentOptions`), under the window's lock and level.
fn rows_for(host: &dyn ClientHost, locked: bool, level: u32) -> (Option<ItemStack>, Vec<Row>) {
    let Some(stack) = host
        .local_held_stack(Hand::Main)
        .filter(|stack| stack.count() > 0)
    else {
        return (None, Vec::new());
    };
    let item = stack.item();
    let takes: Vec<(String, bool)> = host
        .enchantments()
        .into_iter()
        .map(|e| {
            let fits = host.enchantment_supports(&e.id, item);
            (e.id, fits)
        })
        .collect();
    let rows = enchant::rows(
        &takes,
        &stack.enchantments(),
        |a, b| host.enchantments_compatible(a, b),
        // shortcut: enchantability 0 (no rows under validation) is not read: the stack API has no enchantable check.
        true,
        locked,
        level,
    );
    (Some(stack), rows)
}

/// A row's text: the id's path in words, then the level as a roman numeral.
/// shortcut: the translated enchantment name is not read, so it is the id's words.
fn label(row: &Row) -> String {
    const ROMAN: [&str; 11] = [
        "", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X",
    ];
    let path = row.id.rsplit(':').next().unwrap_or(&row.id);
    let words: Vec<String> = path
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        })
        .collect();
    let numeral = ROMAN
        .get(row.level as usize)
        .map_or_else(|| row.level.to_string(), |s| s.to_string());
    format!("{} {numeral}", words.join(" "))
}

/// Draws the window over the open container (`gui_render_post`, after the other layers).
pub fn gui_render_post(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    let (open, level, locked, scroll) = win(|w| (w.open, w.level, w.locked, w.scroll));
    let Some(screen) = state::open().filter(|_| open) else {
        return;
    };
    let (held, rows) = rows_for(host, locked, level);
    let scroll = win(|w| match w.grab {
        Some((start_y, start)) => {
            w.scroll = drag(start, start_y, screen.mouse[1], rows.len());
            w.scroll
        }
        None => scroll,
    });
    let batch: &mut dyn DrawContext = &mut *event.batch;
    let o = origin(batch.size());
    batch.fill([o[0], o[1], W, H], PANEL);
    batch.text("Enchant", [o[0] + 12.0, o[1] + 6.0], LABEL, false);
    batch.text("Level", [o[0] + 19.0, o[1] + 20.0], LABEL, false);
    batch.fill(at(o, [SLOT[0] - 1.0, SLOT[1] - 1.0, 18.0, 18.0]), BUTTON);
    if let Some(stack) = &held {
        batch.item_stack(stack, [o[0] + SLOT[0], o[1] + SLOT[1]], 16.0);
    }
    // shortcut: the number's centre is estimated from its digit count, not measured.
    let digits_x = if level >= enchant::LEVEL_MAX {
        27.0
    } else {
        30.0
    };
    batch.text(
        &level.to_string(),
        [o[0] + digits_x, o[1] + 34.0],
        LEVEL_INK,
        false,
    );
    for (rect, text) in [(PREV, "<"), (NEXT, ">")] {
        batch.fill(at(o, rect), BUTTON);
        batch.text(
            text,
            [o[0] + rect[0] + 3.0, o[1] + rect[1] + 2.0],
            BUTTON_INK,
            false,
        );
    }
    batch.fill(at(o, LOCK), BUTTON);
    let lock = if locked { "Locked" } else { "Unlocked" };
    batch.text(
        lock,
        [o[0] + LOCK[0] + 6.0, o[1] + LOCK[1] + 2.0],
        BUTTON_INK,
        false,
    );

    let first = enchant::first_row(rows.len(), scroll);
    for (i, row) in rows
        .iter()
        .skip(first)
        .take(enchant::ROWS_SHOWN)
        .enumerate()
    {
        let (x, y) = (o[0] + ROW_X, o[1] + ROW_Y + i as f32 * ROW_H);
        let (fill, ink) = match row.state {
            State::Free => (ROW_FREE, INK_FREE),
            State::Conflict => (ROW_CONFLICT, INK_CONFLICT),
            State::On => (ROW_ON, INK_ON),
        };
        batch.fill([x, y, ROW_W, ROW_H], fill);
        // A long name is cut before the scroll bar, its level is kept.
        let whole = label(row);
        let (mut name, level) = whole.rsplit_once(' ').unwrap_or((&whole, ""));
        let mut text = whole.clone();
        while batch.text_width(&text) > ROW_W - 6.0 && !name.is_empty() {
            name = &name[..name.char_indices().last().map_or(0, |(i, _)| i)];
            text = format!("{name} {level}");
        }
        batch.text(&text, [x + 4.0, y + 5.0], ink, false);
    }
    if rows.len() > enchant::ROWS_SHOWN {
        let bx = o[0] + ROW_X + ROW_W;
        let thumb_h = bar_h(rows.len());
        let thumb_y = o[1] + ROW_Y + (bar_empty(rows.len()) * scroll + 0.5).floor();
        batch.fill([bx, o[1] + ROW_Y, BAR_W, LIST_H], TRACK);
        batch.fill([bx, thumb_y, BAR_W, thumb_h], THUMB);
    }
}

/// Presses on the window: its buttons, the scrollbar, and a row (a click adds or removes that enchantment).
/// Any press inside the window is taken, so it does not reach the container's slots.
pub fn press(host: &dyn ClientHost, button: i32, mouse: [f32; 2]) -> bool {
    let (open, level, locked, scroll) = win(|w| (w.open, w.level, w.locked, w.scroll));
    if !open || state::open().is_none() {
        return false;
    }
    let o = origin(state::ui(|ui| ui.window));
    if !inside([o[0], o[1], W, H], mouse) {
        return false;
    }
    if button != 0 {
        return true;
    }
    let (_, rows) = rows_for(host, locked, level);
    if inside(at(o, PREV), mouse) {
        win(|w| w.level = enchant::step(w.level, false));
    } else if inside(at(o, NEXT), mouse) {
        win(|w| w.level = enchant::step(w.level, true));
    } else if inside(at(o, LOCK), mouse) {
        win(|w| w.locked = !w.locked);
    } else if rows.len() > enchant::ROWS_SHOWN
        && inside([o[0] + ROW_X + ROW_W, o[1] + ROW_Y, BAR_W, LIST_H], mouse)
    {
        let bh = bar_h(rows.len());
        let empty = bar_empty(rows.len());
        let rel = mouse[1] - o[1];
        let thumb_y = ROW_Y + (empty * scroll + 0.5).floor();
        win(|w| {
            if rel < thumb_y {
                w.scroll = ((rel - ROW_Y) / empty).clamp(0.0, 1.0);
            } else if rel > thumb_y + bh {
                w.scroll = ((rel - ROW_Y - bh + 1.0) / empty).clamp(0.0, 1.0);
            } else {
                w.grab = Some((mouse[1], scroll));
            }
        });
    } else if inside([o[0] + ROW_X, o[1] + ROW_Y, ROW_W, LIST_H], mouse) {
        let index = ((mouse[1] - o[1] - ROW_Y) / ROW_H).floor() as usize
            + enchant::first_row(rows.len(), scroll);
        if let Some(row) = rows.get(index)
            && let Some(next) = enchant::click(row, level)
            && let Ok(mut queue) = QUEUE.lock()
        {
            queue.push(Set {
                id: row.id.clone(),
                level: next as i32,
            });
        }
    }
    true
}

/// The release ends a scrollbar drag; it is taken while the window is open.
pub fn release() -> bool {
    win(|w| {
        w.grab = None;
        w.open
    })
}

/// X opens the window over the container (`lastKeyTyped`, gated by `enchant`); Escape closes it.
pub fn key(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> bool {
    if win(|w| w.open) && event.key == "key.keyboard.escape" {
        close();
        return true;
    }
    if !host.key_mapping_matches(NAMESPACE, "enchant", event.key, event.modifiers)
        || state::open().is_none()
        || state::ui(|ui| ui.focused)
        || !permitted(host)
    {
        return false;
    }
    win(|w| w.open = true);
    true
}

/// The container closed: the window closes with it.
pub fn close() {
    win(|w| {
        w.open = false;
        w.grab = None;
    });
}

/// Sends the queued changes, on the client tick.
pub fn flush(host: &mut dyn ClientHost) {
    let pending: Vec<Set> = QUEUE
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default();
    let Some(sender) = SET.get() else {
        return;
    };
    for set in pending {
        let _ = sender.send(host, &set);
    }
}
