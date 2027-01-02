//! The item panel beside a container screen: `ItemPanel` and the pager, quantity row and search box of
//! `LayoutStyleDefault.layout` (`:8-50`). Drawn in `gui_render_post`; its clicks, wheel and keys are taken
//! here, and anything outside its rectangles is left to the game.

use super::buttons;
use super::net;
use super::recipes::{self, Want};
use super::state::{self, Action, Open, Ui};
use mod_api::{ClientHost, DrawContext, ItemStack, KeyRegistration, Registrar, Text};
use nei::cheat::{self, Feature, Mode};
use nei::items::{self, CELL, Entry, Grid};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

const WHITE: u32 = 0xff_ff_ff_ff;

/// Whether the quantity field (`ItemQuantityField`) has the focus; digits and Backspace go to it.
static QUANTITY_FOCUS: AtomicBool = AtomicBool::new(false);

/// The stack a middle click picked up (`ItemPanel.draggedStack`): it follows the pointer until the next click.
static DRAGGED: Mutex<Option<ItemStack>> = Mutex::new(None);

fn clear_drag() {
    if let Ok(mut dragged) = DRAGGED.lock() {
        *dragged = None;
    }
}

/// The Search tab's stacks and their entries, index for index.
struct List {
    entries: Vec<Entry>,
    stacks: Vec<ItemStack>,
}

static LIST: Mutex<Option<List>> = Mutex::new(None);

/// The subsets' display names, in tab order (the drop-down's rows), and whether the drop-down is open.
static SUBSETS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
static DROPDOWN_OPEN: AtomicBool = AtomicBool::new(false);
/// The subset keys shown as hidden: their items leave the panel (the drop-down row toggles one).
static HIDDEN_SUBSETS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The subset key a creative tab's display name gives: lower-case, spaces as `_`.
fn subset_key(name: &str) -> String {
    name.to_lowercase().replace(' ', "_")
}

/// One `minecraft:spawner` per spawnable mob, named "<Mob> Spawner", made from each spawn egg of the list
/// (`ItemMobSpawner`). The stack is read from SNBT, so the server gets the same text when it is given.
// shortcut: the mob's name is its id's words, not the game's translated name.
fn spawners(host: &dyn ClientHost, stacks: &[ItemStack]) -> Vec<ItemStack> {
    stacks
        .iter()
        .filter_map(|stack| {
            let id = stack.item().id(host).to_string();
            let mob = id.strip_prefix("minecraft:")?.strip_suffix("_spawn_egg")?;
            let title: Vec<String> = mob
                .split('_')
                .map(|word| {
                    let mut chars = word.chars();
                    chars
                        .next()
                        .map(|c| c.to_uppercase().chain(chars).collect())
                        .unwrap_or_default()
                })
                .collect();
            let text = format!(
                r#"{{id:"minecraft:spawner",count:1,components:{{"minecraft:block_entity_data":{{id:"minecraft:mob_spawner",SpawnData:{{entity:{{id:"minecraft:{mob}"}}}}}},"minecraft:custom_name":{{text:"{} Spawner",italic:false}}}}}}"#,
                title.join(" ")
            );
            host.item_from_snbt(&text)
        })
        .collect()
}

/// Lists the Search tab's items again: at the first frame, after a reload and after the recipes change.
pub fn rebuild(host: &dyn ClientHost) {
    let mut stacks = host.creative_search_items();
    let spawners = spawners(host, &stacks);
    stacks.extend(spawners);
    // The creative tabs are the subsets; Search, Hotbar and Inventory are not.
    let mut subsets: Vec<(String, String)> = Vec::new();
    let mut members: std::collections::HashMap<String, Vec<String>> = Default::default();
    if let Ok(tabs) = host.built_creative_tabs() {
        for tab in tabs.tabs.iter() {
            let key = subset_key(&tab.display_name);
            if matches!(
                tab.id.to_string().as_str(),
                "minecraft:search" | "minecraft:hotbar" | "minecraft:inventory"
            ) {
                continue;
            }
            for stack in &tab.display_items {
                members
                    .entry(stack.item().id(host).to_string())
                    .or_default()
                    .push(key.clone());
            }
            subsets.push((tab.display_name.clone(), key));
        }
    }
    if let Ok(mut list) = SUBSETS.lock() {
        *list = subsets;
    }
    let entries = stacks
        .iter()
        .enumerate()
        .map(|(order, stack)| {
            let id = stack.item().id(host).to_string();
            let subsets = members.get(&id).cloned().unwrap_or_default();
            Entry {
                id,
                name: host.hover_name(stack).to_lowercase(),
                order,
                subsets,
            }
        })
        .collect();
    if let Ok(mut list) = LIST.lock() {
        *list = Some(List { entries, stacks });
    }
}

fn with_list<R>(f: impl FnOnce(&List) -> R) -> Option<R> {
    let guard = LIST.lock().ok()?;
    guard.as_ref().map(f)
}

fn built() -> bool {
    with_list(|_| ()).is_some()
}

fn entry_stack(entry: usize) -> Option<ItemStack> {
    with_list(|list| list.stacks.get(entry).cloned()).flatten()
}

fn entry_id(entry: usize) -> Option<String> {
    with_list(|list| list.entries.get(entry).map(|e| e.id.clone())).flatten()
}

/// Where the panel's parts sit, in GUI pixels (`LayoutStyleDefault.layout`, `:8-50`).
struct Geo {
    panel: [f32; 4],
    origin: [f32; 2],
    grid: Grid,
    prev: [f32; 4],
    next: [f32; 4],
    label: [f32; 2],
    search: [f32; 4],
    less: [f32; 4],
    more: [f32; 4],
    quantity: [f32; 4],
    /// The subset drop-down button at the top of the panel.
    dropdown: [f32; 4],
}

/// `cl` is the container's left edge, `cw` its width, `window` the GUI size.
fn geo(open: &Open, window: [f32; 2], cheating: bool) -> Geo {
    let [cl, _, cw, _] = open.rect;
    let [ww, wh] = window;
    let mid = (cw + ww) / 2.0;
    let prev_w = cl / 3.0;
    let prev = [mid + 2.0, 2.0, prev_w, 16.0];
    let next = [ww - prev_w - 2.0, 2.0, prev_w, 16.0];
    let label = [cl * 1.5 + cw + 1.0, prev[1] + 5.0];
    let (px, py) = (mid + 3.0, 18.0);
    let pw = (ww - 3.0 - px).max(0.0);
    // The panel is 15 pixels shorter when cheat mode is off: the item row is not there (`:30-36`).
    let ph = (wh - 15.0 - py + if cheating { 0.0 } else { 15.0 }).max(0.0);
    // shortcut: the drop-down row takes the panel's top 18 px, and the search box is placed by us (the spec gives no
    // place): a row of 16 at the bottom of the grid.
    let top = py + 18.0;
    let grid_h = (ph - 36.0 - 18.0).max(0.0);
    let search = [px, top + grid_h + 2.0, pw, 16.0];
    let row = wh - 18.0;
    let less = [prev[0], row, 16.0, 16.0];
    let more = [ww - 18.0, row, 16.0, 16.0];
    let quantity = [
        less[0] + 18.0,
        row,
        (more[0] - less[0] - 36.0).max(0.0),
        16.0,
    ];
    Geo {
        panel: [px, py, pw, ph],
        origin: [px, top],
        grid: Grid::new(pw, grid_h),
        dropdown: [px, py, pw, 16.0],
        prev,
        next,
        label,
        search,
        less,
        more,
        quantity,
    }
}

/// The panel for one frame: the geometry, the visible items and the page.
struct View {
    geo: Geo,
    hidden: bool,
    cheating: bool,
    focused: bool,
    search: String,
    quantity: u32,
    /// Indexes into the list of the items shown, in catalog order, all pages.
    vis: Vec<usize>,
    page: usize,
    pages: usize,
}

fn view(open: &Open, ui: &Ui) -> View {
    let geo = geo(open, ui.window, ui.cheating);
    let hidden_subsets = HIDDEN_SUBSETS.lock().map(|h| h.clone()).unwrap_or_default();
    let vis: Vec<usize> = with_list(|list| {
        items::visible(&list.entries, &ui.search, |id| ui.hidden.contains(id))
            .into_iter()
            .filter(|&i| {
                !list.entries[i]
                    .subsets
                    .iter()
                    .any(|s| hidden_subsets.contains(s))
            })
            .collect()
    })
    .unwrap_or_default();
    let pages = geo.grid.pages(vis.len());
    View {
        geo,
        hidden: ui.panel_hidden,
        cheating: ui.cheating,
        focused: ui.focused,
        search: ui.search.clone(),
        quantity: ui.quantity,
        page: items::turn(ui.page, 0, pages),
        pages,
        vis,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Hit {
    Prev,
    Next,
    Search,
    Less,
    More,
    /// A cell with the item at this index into `View::vis`.
    Cell(usize),
    /// The quantity field between - and +.
    Quantity,
    /// The panel's own ground.
    Other,
}

/// What the pointer is over, among the panel's rectangles; None outside them all.
fn hit(v: &View, p: [f32; 2]) -> Option<Hit> {
    if v.hidden {
        return None;
    }
    let inside =
        |r: [f32; 4]| p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3];
    let g = &v.geo;
    if inside(g.prev) {
        return Some(Hit::Prev);
    }
    if inside(g.next) {
        return Some(Hit::Next);
    }
    if inside(g.search) {
        return Some(Hit::Search);
    }
    if v.cheating {
        if inside(g.less) {
            return Some(Hit::Less);
        }
        if inside(g.more) {
            return Some(Hit::More);
        }
        if inside(g.quantity) {
            return Some(Hit::Quantity);
        }
    }
    if inside(g.panel) {
        let per = g.grid.per_page();
        let cell = items::cell_at(g.grid, g.origin, p)
            .map(|k| v.page * per + k)
            .filter(|&i| i < v.vis.len());
        return Some(cell.map_or(Hit::Other, Hit::Cell));
    }
    None
}

fn inside_rect(r: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}

/// The drop-down's row for subset `i`, under the button.
fn dropdown_row(g: &Geo, i: usize) -> [f32; 4] {
    [
        g.dropdown[0],
        g.dropdown[1] + 16.0 + 12.0 * i as f32,
        g.dropdown[2],
        12.0,
    ]
}

fn subset_count() -> usize {
    SUBSETS.lock().map(|s| s.len()).unwrap_or(0)
}

/// Shows or hides subset `i`: its items leave or return to the panel.
fn toggle_subset(i: usize) {
    let Some(key) = SUBSETS
        .lock()
        .ok()
        .and_then(|s| s.get(i).map(|(_, k)| k.clone()))
    else {
        return;
    };
    if let Ok(mut hidden) = HIDDEN_SUBSETS.lock() {
        match hidden.iter().position(|k| *k == key) {
            Some(p) => {
                hidden.remove(p);
            }
            None => hidden.push(key),
        }
    }
}

/// The drop-down button and, when open, its rows: `[x]` shown, `[ ]` hidden.
fn dropdown(batch: &mut dyn DrawContext, g: &Geo) {
    let open = DROPDOWN_OPEN.load(Ordering::Relaxed);
    button(
        batch,
        g.dropdown,
        if open { "Subsets ^" } else { "Subsets v" },
    );
    if !open {
        return;
    }
    let hidden = HIDDEN_SUBSETS.lock().map(|h| h.clone()).unwrap_or_default();
    let names = SUBSETS.lock().map(|s| s.clone()).unwrap_or_default();
    for (i, (name, key)) in names.iter().enumerate() {
        let r = dropdown_row(g, i);
        batch.fill(r, 0xff_20_20_20);
        let mark = if hidden.contains(key) { "[ ] " } else { "[x] " };
        batch.text(
            &format!("{mark}{name}"),
            [r[0] + 3.0, r[1] + 2.0],
            WHITE,
            false,
        );
    }
}

fn button(batch: &mut dyn DrawContext, rect: [f32; 4], label: &str) {
    batch.fill(rect, 0xff_3a_3a_3a);
    let x = rect[0] + (rect[2] - batch.text_width(label)) / 2.0;
    batch.text(label, [x, rect[1] + 4.0], WHITE, true);
}

/// Draws the panel over the container screen (`gui_render_post`); also keeps the window size for the layout.
pub fn frame(host: &dyn ClientHost, batch: &mut dyn DrawContext) {
    let window = batch.size();
    state::ui(|ui| ui.window = window);
    if !built() {
        rebuild(host);
    }
    let Some(open) = state::open() else {
        clear_drag();
        return;
    };
    let v = state::ui(|ui| view(&open, ui));
    if v.hidden {
        return;
    }
    let g = &v.geo;
    batch.fill(g.panel, 0x78_00_00_00);
    let per = g.grid.per_page();
    let start = (v.page * per).min(v.vis.len());
    let end = (start + per).min(v.vis.len());
    let hovered = hit(&v, open.mouse);
    let hovered_cell = match hovered {
        Some(Hit::Cell(i)) => Some(i),
        _ => None,
    };
    for (k, &entry) in v.vis[start..end].iter().enumerate() {
        let x = g.origin[0] + g.grid.margin[0] + (k % g.grid.cols) as f32 * CELL;
        let y = g.origin[1] + g.grid.margin[1] + (k / g.grid.cols) as f32 * CELL;
        if hovered_cell == Some(start + k) {
            batch.fill([x, y, CELL, CELL], 0x80_ff_ff_ff);
        }
        if let Some(stack) = entry_stack(entry) {
            batch.gui_draw_item_with(&stack, [x + 1.0, y + 1.0], None);
        }
    }
    dropdown(batch, g);
    button(batch, g.prev, "Prev");
    button(batch, g.next, "Next");
    let shown_page = if v.pages == 0 { 0 } else { v.page + 1 };
    let page = format!("({shown_page}/{})", v.pages);
    let x = g.label[0] - batch.text_width(&page) / 2.0;
    batch.text(&page, [x, g.label[1]], WHITE, true);
    batch.fill(g.search, 0xff_00_00_00);
    let text_at = [g.search[0] + 3.0, g.search[1] + 4.0];
    if v.focused || !v.search.is_empty() {
        let caret = if v.focused { "_" } else { "" };
        // A long text shows its end, where the player types.
        let mut text = format!("{}{caret}", v.search);
        while batch.text_width(&text) > g.search[2] - 6.0 && !text.is_empty() {
            text.remove(0);
        }
        batch.text(&text, text_at, WHITE, true);
    } else {
        batch.text("Search", text_at, 0xff_80_80_80, false);
    }
    if v.cheating {
        button(batch, g.less, "-");
        button(batch, g.more, "+");
        batch.fill(g.quantity, 0xff_00_00_00);
        let at = [g.quantity[0] + 3.0, g.quantity[1] + 4.0];
        let caret = if QUANTITY_FOCUS.load(Ordering::Relaxed) {
            "_"
        } else {
            ""
        };
        batch.text(&format!("{}{caret}", v.quantity), at, WHITE, true);
    }
    if let Some(stack) = DRAGGED.lock().ok().and_then(|d| d.clone()) {
        batch.gui_draw_item_with(&stack, [open.mouse[0] - 8.0, open.mouse[1] - 8.0], None);
    }
    if let Some(i) = hovered_cell
        && let Some(stack) = entry_stack(v.vis[i])
    {
        let name = host.hover_name(&stack);
        let _ = batch.gui_tooltip(&[Text::literal(name)], open.mouse);
    }
}

/// The panel's rectangles for the engine's exclusion areas, so recipe viewers keep clear of them.
pub fn exclusions(areas: &mut Vec<[f32; 4]>) {
    let Some(open) = state::open() else { return };
    let (window, hidden, cheating) = state::ui(|ui| (ui.window, ui.panel_hidden, ui.cheating));
    if hidden {
        return;
    }
    let g = geo(&open, window, cheating);
    areas.extend([g.panel, g.prev, g.next, g.dropdown]);
    if cheating {
        areas.push([g.less[0], g.less[1], g.more[0] + 16.0 - g.less[0], 16.0]);
    }
}

/// A mouse press over the open screen: true when the panel takes it. The item's action is queued for the tick.
pub fn press(host: &dyn ClientHost, button: i32, modifiers: u32, mouse: [f32; 2]) -> bool {
    let Some(open) = state::open() else {
        return false;
    };
    // +/- step: Ctrl 64, Shift 10, else 1; Ctrl wins (`LayoutManager`, `:319`, `:336`). Engine bits: Shift 1, Ctrl 2.
    let step = if modifiers & 2 != 0 {
        64
    } else if modifiers & 1 != 0 {
        10
    } else {
        1
    };
    state::ui(|ui| {
        ui.focused = false;
        ui.press_taken = false;
        QUANTITY_FOCUS.store(false, Ordering::Relaxed);
        if !ui.panel_hidden {
            let g = geo(&open, ui.window, ui.cheating);
            let list_open = DROPDOWN_OPEN.load(Ordering::Relaxed);
            if list_open
                && let Some(i) =
                    (0..subset_count()).find(|&i| inside_rect(dropdown_row(&g, i), mouse))
            {
                toggle_subset(i);
                return true;
            }
            if inside_rect(g.dropdown, mouse) {
                DROPDOWN_OPEN.store(!list_open, Ordering::Relaxed);
                return true;
            }
            DROPDOWN_OPEN.store(false, Ordering::Relaxed);
        }
        // A stack in hand is placed or dropped by the next click (`handleDraggedClick`). shortcut: a click on a slot
        // does not place it (no client call sets a slot yet): it is dropped there too.
        if DRAGGED.lock().is_ok_and(|d| d.is_some()) {
            ui.press_taken = true;
            clear_drag();
            return true;
        }
        let v = view(&open, ui);
        let Some(over) = hit(&v, mouse) else {
            return false;
        };
        ui.press_taken = true;
        // A stack on the cursor is deleted on the panel, by the right button one at a time (`handleClick`).
        let held = host.screen_menu().and_then(|menu| menu.carried(host));
        if matches!(held, Some(Some(_)))
            && matches!(over, Hit::Cell(_) | Hit::Other)
            && net::allowed(Feature::Delete)
        {
            net::queue(net::Request::DeleteHeld { one: button == 1 });
            return true;
        }
        match over {
            // The right button empties a text field (`TextField.handleClick`).
            Hit::Search => {
                ui.focused = true;
                if button == 1 {
                    ui.search.clear();
                }
            }
            Hit::Prev => ui.page = items::turn(v.page as i64, -1, v.pages) as i64,
            Hit::Next => ui.page = items::turn(v.page as i64, 1, v.pages) as i64,
            // The -/+ buttons take the left click only (`rightclick` returns false in the original).
            Hit::Less if button == 0 => ui.quantity = ui.quantity.saturating_sub(step),
            Hit::More if button == 0 => {
                ui.quantity = ui.quantity.saturating_add(step).min(i32::MAX as u32)
            }
            Hit::Less | Hit::More | Hit::Other => {}
            Hit::Quantity => {
                QUANTITY_FOCUS.store(true, Ordering::Relaxed);
                if button == 1 {
                    ui.quantity = 0;
                }
            }
            Hit::Cell(i) => {
                let Some(stack) = entry_stack(v.vis[i]) else {
                    return true;
                };
                let max = host.max_stack_size(stack.item()).unwrap_or(64);
                // The quantity field's number; 0 is a full stack (`cheatItem`, `:124-129`).
                let amount = if ui.quantity == 0 { max } else { ui.quantity };
                let action = match (button, ui.cheating) {
                    (0, true) => Action::Give(stack, amount),
                    (1, true) => Action::Give(stack, 1),
                    (0, false) => Action::Show(stack, Want::Making),
                    (1, false) => Action::Show(stack, Want::Using),
                    (2, _) => {
                        let mut copy = stack.clone();
                        let _ = copy.set_count(amount.min(max));
                        if let Ok(mut dragged) = DRAGGED.lock() {
                            *dragged = Some(copy);
                        }
                        return true;
                    }
                    _ => return true,
                };
                ui.queue.push(action);
            }
        }
        true
    })
}

/// A mouse release: true when the press it ends was taken by the panel.
pub fn release() -> bool {
    state::ui(|ui| std::mem::take(&mut ui.press_taken))
}

/// The wheel over the panel turns one page (up to the previous, down to the next).
pub fn scroll(mouse: [f32; 2], wheel: [f64; 2]) -> bool {
    let Some(open) = state::open() else {
        return false;
    };
    state::ui(|ui| {
        let v = view(&open, ui);
        if hit(&v, mouse).is_none() {
            return false;
        }
        if wheel[1] != 0.0 {
            let step = if wheel[1] > 0.0 { -1 } else { 1 };
            ui.page = items::turn(v.page as i64, step, v.pages) as i64;
        }
        true
    })
}

/// A key on the open screen: true when the panel takes it. While the search box is focused every key is taken.
pub fn key(host: &dyn ClientHost, key: &str, modifiers: u32) -> bool {
    let Some(open) = state::open() else {
        return false;
    };
    let action = ["recipe", "usage", "hide", "prev", "next"]
        .into_iter()
        .find(|id| host.key_mapping_matches(nei::NAMESPACE, id, key, modifiers));
    let quantity = QUANTITY_FOCUS.load(Ordering::Relaxed);
    state::ui(|ui| {
        if ui.focused || quantity {
            match key {
                "key.keyboard.escape" | "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                    ui.focused = false;
                    QUANTITY_FOCUS.store(false, Ordering::Relaxed);
                }
                "key.keyboard.backspace" if quantity => ui.quantity /= 10,
                "key.keyboard.backspace" => {
                    ui.search.pop();
                }
                _ => {}
            }
            return true;
        }
        let Some(action) = action else { return false };
        let v = view(&open, ui);
        let over = hit(&v, open.mouse);
        match action {
            "prev" => ui.page = items::turn(v.page as i64, -1, v.pages) as i64,
            "next" => ui.page = items::turn(v.page as i64, 1, v.pages) as i64,
            "recipe" | "usage" => {
                // The panel's item under the pointer, else the slot's item.
                let stack = match over {
                    Some(Hit::Cell(i)) => entry_stack(v.vis[i]),
                    _ => host.screen_hovered_stack(),
                };
                let Some(stack) = stack else { return false };
                let want = if action == "recipe" {
                    Want::Making
                } else {
                    Want::Using
                };
                ui.queue.push(Action::Show(stack, want));
            }
            // O: hides the item under the pointer, else the panel's own Hide\Show.
            _ => match over {
                Some(Hit::Cell(i)) => {
                    let Some(id) = entry_id(v.vis[i]) else {
                        return false;
                    };
                    ui.hidden.insert(id);
                }
                _ => match host.screen_hovered_item() {
                    Some(item) => {
                        ui.hidden.insert(item.id(host).to_string());
                    }
                    None => ui.panel_hidden = !ui.panel_hidden,
                },
            },
        }
        true
    })
}

/// A character typed while the search box is focused: it takes the character. `field_free` is whether no
/// vanilla text box has the focus.
pub fn typed(c: char, field_free: bool) -> bool {
    if !field_free || c.is_control() {
        return false;
    }
    if QUANTITY_FOCUS.load(Ordering::Relaxed) {
        // `ItemQuantityField.isValid`: digits only, and the value stays an int.
        if let Some(d) = c.to_digit(10) {
            state::ui(|ui| {
                let next = ui.quantity as u64 * 10 + d as u64;
                if next <= i32::MAX as u64 {
                    ui.quantity = next as u32;
                }
            });
        }
        return true;
    }
    state::ui(|ui| {
        if !ui.focused {
            return false;
        }
        ui.search.push(c);
        true
    })
}

/// Declares the panel's key bindings (`KeyMapping` ids of `not_enough_items`).
pub fn register_keys(r: &mut dyn Registrar) {
    for (id, label, key) in [
        ("recipe", "Recipe", "key.keyboard.r"),
        ("usage", "Usage", "key.keyboard.u"),
        ("prev", "Prev Page", "key.keyboard.page.up"),
        ("next", "Next Page", "key.keyboard.page.down"),
        ("hide", "Hide\\Show", "key.keyboard.o"),
    ] {
        r.register_key_mapping(
            KeyRegistration::new(id, key)
                .label(label)
                .category("key.categories.not_enough_items"),
        );
    }
}

/// Runs the actions the hooks queued, on the tick with the mutable host.
pub fn drain(host: &mut dyn ClientHost) {
    // Items are given only in Cheat mode and when the server granted it; otherwise the panel shows recipes.
    let cheating = cheat::effective_mode(&buttons::current(host)) == Mode::Cheat
        && net::allowed(Feature::Item);
    state::ui(|ui| ui.cheating = cheating);
    for action in state::take_queue() {
        match action {
            Action::Show(stack, want) => {
                recipes::show(host, &stack, want);
            }
            Action::Give(stack, count) => give_stacks(host, &stack, count),
        }
    }
}

/// A quantity as stacks of the item's maximum, one slot each (`NEIClientUtils.giveStack`, `:182-186`).
// shortcut: at most 64 stacks a click, the rest of a larger quantity is not given.
fn give_stacks(host: &mut dyn ClientHost, stack: &ItemStack, count: u32) {
    let max = host.max_stack_size(stack.item()).unwrap_or(64).max(1);
    let mut left = count;
    for _ in 0..64 {
        if left == 0 {
            break;
        }
        let n = left.min(max);
        net::give(host, stack, n);
        left -= n;
    }
}
