//! The recipe and usage screens (NEI's `GuiRecipe` and `TemplateRecipeHandler`). The client's recipes
//! are read when they arrive, or at the first look; the view is drawn over the open container screen and takes
//! its input. It is no screen of the engine's: those do not open over the player's own inventory.

use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Instant;

use mod_api::*;
use nei::recipes::{self as model, BLOCK_H, FUEL_KIND, Index, Layout, PER_PAGE};
use rekkit_hooks::game::seen;

const MOD: &str = "not_enough_items";
const PANEL_W: f32 = 166.0;
const TITLE_H: f32 = 20.0;
const FOOT_H: f32 = 20.0;
const PANEL: u32 = 0xff_c6_c6_c6;
const SLOT: u32 = 0xff_8b_8b_8b;
const ARROW: u32 = 0xff_a0_a0_a0;
const BUTTON: u32 = 0xff_a0_a0_a0;
const INK: u32 = 0xff_00_00_00;

/// Which recipes to show for a stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    /// Recipes that make it (R, left click).
    Making,
    /// Recipes that use it (U, right click).
    Using,
}

/// One screen's place: the item, what it asks, and the tab and page shown.
#[derive(Clone, Debug, PartialEq)]
struct View {
    item: String,
    want: Want,
    tab: usize,
    page: usize,
}

/// The client's recipes, read on `recipes_received` or at the first look; None until then.
static INDEX: Mutex<Option<Index>> = Mutex::new(None);
/// The screen's history: the last is shown, Backspace pops one.
static VIEWS: Mutex<Vec<View>> = Mutex::new(Vec::new());
/// The recipe to fill the grid with, and whether as often as it goes: a click has no `&mut` host, the tick does.
static FILL: Mutex<Option<(String, bool)>> = Mutex::new(None);
/// The window of the last frame, for the mouse hooks.
static WINDOW: Mutex<[f32; 2]> = Mutex::new([0.0, 0.0]);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Opens the view over the container for `stack`; false when there is nothing to show.
pub fn show(host: &mut dyn ClientHost, stack: &ItemStack, want: Want) -> bool {
    look(&*host, key_of(&*host, stack), want)
}

/// The index key of a stack: its item, and its potion when it is one (`Index::key`).
fn key_of(host: &dyn ClientHost, stack: &ItemStack) -> String {
    let seen = seen(host, stack);
    model::key(&seen.item, potion_of(stack).as_deref())
}

/// The potion id in a stack's `minecraft:potion_contents`, if it has one.
fn potion_of(stack: &ItemStack) -> Option<String> {
    let components = stack.components()?.as_nbt();
    let Some(Tag::Compound(contents)) = components.get(&"minecraft:potion_contents".into()) else {
        return None;
    };
    match contents.get(&"potion".into()) {
        Some(Tag::String(id)) => id.to_string().ok(),
        _ => None,
    }
}

/// Whether the view is open over the container screen.
pub fn viewing() -> bool {
    !lock(&VIEWS).is_empty()
}

pub fn close() {
    lock(&VIEWS).clear();
}

fn look(host: &dyn ClientHost, item: String, want: Want) -> bool {
    if lock(&INDEX).is_none() {
        rebuild(host);
    }
    let has = lock(&INDEX)
        .as_ref()
        .is_some_and(|index| !list_for(index, &item, want).is_empty());
    if has {
        push_view(item, want);
    }
    has
}

fn list_for(index: &Index, item: &str, want: Want) -> Vec<usize> {
    match want {
        Want::Making => index.making(item).to_vec(),
        Want::Using => index.using(item).to_vec(),
    }
}

/// The stack of an index key (`model::key`): the item, with its potion when the key names one.
fn stack_of(host: &dyn ClientHost, key: &str) -> Option<ItemStack> {
    let (id, potion) = key.split_once('|').unwrap_or((key, ""));
    if !potion.is_empty() {
        return host.item_from_snbt(&format!(
            r#"{{id:"{id}",count:1,components:{{"minecraft:potion_contents":{{potion:"{potion}"}}}}}}"#
        ));
    }
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    Some(ItemStack::of(key))
}

/// The item a slot shows this tick: alternatives take turns, one a second (`Recipe` cycles every 20 ticks).
fn shown(items: &[String]) -> Option<&String> {
    if items.is_empty() {
        return None;
    }
    // shortcut: wall clock, not the game's tick (it runs on while the game is paused).
    static START: OnceLock<Instant> = OnceLock::new();
    let turn = START.get_or_init(Instant::now).elapsed().as_secs();
    items.get(turn as usize % items.len())
}

fn current_view() -> Option<View> {
    lock(&VIEWS).last().cloned()
}

fn update_view(f: impl FnOnce(&mut View)) {
    if let Some(view) = lock(&VIEWS).last_mut() {
        f(view);
    }
}

fn push_view(item: String, want: Want) {
    lock(&VIEWS).push(View {
        item,
        want,
        tab: 0,
        page: 0,
    });
}

fn step(i: usize, len: usize, d: isize) -> usize {
    (i as isize + d).rem_euclid(len as isize) as usize
}

/// The panel's top left in GUI pixels, centred in the window.
fn origin(window: [f32; 2]) -> [f32; 2] {
    [
        ((window[0] - PANEL_W) / 2.0).floor(),
        ((window[1] - panel_h()) / 2.0).floor(),
    ]
}

fn panel_h() -> f32 {
    TITLE_H + PER_PAGE as f32 * BLOCK_H + FOOT_H
}

fn block_origin(origin: [f32; 2], n: usize) -> [f32; 2] {
    [origin[0], origin[1] + TITLE_H + n as f32 * BLOCK_H]
}

fn tab_prev(origin: [f32; 2]) -> [f32; 4] {
    [origin[0] + 4.0, origin[1] + 3.0, 13.0, 12.0]
}

fn tab_next(origin: [f32; 2]) -> [f32; 4] {
    [origin[0] + PANEL_W - 17.0, origin[1] + 3.0, 13.0, 12.0]
}

fn page_prev(origin: [f32; 2]) -> [f32; 4] {
    [
        origin[0] + 4.0,
        origin[1] + panel_h() - FOOT_H + 3.0,
        13.0,
        12.0,
    ]
}

fn page_next(origin: [f32; 2]) -> [f32; 4] {
    [
        origin[0] + PANEL_W - 17.0,
        origin[1] + panel_h() - FOOT_H + 3.0,
        13.0,
        12.0,
    ]
}

/// The "?" that fills the grid from the recipe on block `n`.
fn overlay_rect(origin: [f32; 2], n: usize) -> [f32; 4] {
    let block = block_origin(origin, n);
    [
        block[0] + PANEL_W - 16.0,
        block[1] + BLOCK_H / 2.0 - 6.0,
        13.0,
        12.0,
    ]
}

fn inside(rect: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= rect[0] && p[0] < rect[0] + rect[2] && p[1] >= rect[1] && p[1] < rect[1] + rect[3]
}

/// A slot or result on the page: its rectangle and the items it shows.
struct Hit {
    rect: [f32; 4],
    items: Vec<String>,
}

fn hits(index: &Index, list: &[usize], page: usize, origin: [f32; 2]) -> Vec<Hit> {
    let mut out = Vec::new();
    for (n, &r) in list.iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        let recipe = &index.recipes[r];
        let block = block_origin(origin, n);
        let layout = recipe.layout();
        for (i, slot) in recipe.slots.iter().enumerate() {
            if slot.items.is_empty() {
                continue;
            }
            let p = model::slot_place(layout, i, recipe.width);
            out.push(Hit {
                rect: [block[0] + p[0] - 1.0, block[1] + p[1] - 1.0, 18.0, 18.0],
                items: slot
                    .items
                    .iter()
                    .map(|item| model::key(item, slot.potion.as_deref()))
                    .collect(),
            });
        }
        if let Some((item, _)) = &recipe.result {
            let p = model::result_place(layout);
            out.push(Hit {
                rect: [block[0] + p[0] - 1.0, block[1] + p[1] - 1.0, 18.0, 18.0],
                items: vec![model::key(item, recipe.result_potion.as_deref())],
            });
        }
    }
    out
}

/// The tab, page and recipe list the screen shows now, clamped.
struct Shown {
    tabs: Vec<(String, Vec<usize>)>,
    tab: usize,
    page: usize,
}

fn shown_state(index: &Index, view: &View) -> Option<Shown> {
    let tabs = model::tabs(&index.recipes, &list_for(index, &view.item, view.want));
    if tabs.is_empty() {
        return None;
    }
    let tab = view.tab.min(tabs.len() - 1);
    let page = view.page.min(model::pages(tabs[tab].1.len()) - 1);
    Some(Shown { tabs, tab, page })
}

/// Keeps the game's tool name short for a tab: `minecraft:crafting_shaped` reads "crafting shaped".
fn tab_name(kind: &str) -> String {
    let path = kind.rsplit(':').next().unwrap_or(kind);
    if kind == FUEL_KIND {
        return "fuel".into();
    }
    path.replace('_', " ")
}

/// Draws the recipe screen over the container: panel, title, tabs, two recipes, paging.
pub fn gui_render_post(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    let batch: &mut dyn DrawContext = &mut *event.batch;
    let window = batch.size();
    *lock(&WINDOW) = window;
    let guard = lock(&INDEX);
    let (Some(index), Some(view)) = (guard.as_ref(), current_view()) else {
        return;
    };
    let Some(state) = shown_state(index, &view) else {
        return;
    };
    let origin = origin(window);
    let (name, list) = (&state.tabs[state.tab].0, &state.tabs[state.tab].1);

    batch.fill([origin[0], origin[1], PANEL_W, panel_h()], PANEL);
    let title = tab_name(name);
    let x = origin[0] + (PANEL_W - batch.text_width(&title)) / 2.0;
    batch.text(&title, [x, origin[1] + 6.0], INK, false);
    for (rect, label) in [(tab_prev(origin), "<"), (tab_next(origin), ">")] {
        button(batch, rect, label);
    }
    for (rect, label) in [(page_prev(origin), "<"), (page_next(origin), ">")] {
        button(batch, rect, label);
    }

    for (n, &r) in list
        .iter()
        .skip(state.page * PER_PAGE)
        .take(PER_PAGE)
        .enumerate()
    {
        let recipe = &index.recipes[r];
        let block = block_origin(origin, n);
        let layout = recipe.layout();
        for (i, slot) in recipe.slots.iter().enumerate() {
            let Some(item) = shown(&slot.items) else {
                continue;
            };
            let p = model::slot_place(layout, i, recipe.width);
            slot_box(batch, [block[0] + p[0], block[1] + p[1]]);
            if let Some(stack) = stack_of(host, &model::key(item, slot.potion.as_deref())) {
                let _ = batch.item_stack(&stack, [block[0] + p[0], block[1] + p[1]], 16.0);
            }
        }
        if let Some((item, count)) = &recipe.result {
            let p = model::result_place(layout);
            let at = [block[0] + p[0], block[1] + p[1]];
            slot_box(batch, at);
            let label = (*count > 1).then(|| count.to_string());
            if let Some(stack) = stack_of(host, &model::key(item, recipe.result_potion.as_deref()))
            {
                batch.gui_draw_item_with(&stack, at, label.as_deref());
            }
        }
        if let Some([x, y, w, h]) = model::arrow(layout) {
            batch.fill([block[0] + x, block[1] + y, w, h], ARROW);
        }
        if !recipe.id.is_empty() {
            button(batch, overlay_rect(origin, n), "?");
        }
    }

    let footer = format!("Page {}/{}", state.page + 1, model::pages(list.len()));
    let x = origin[0] + (PANEL_W - batch.text_width(&footer)) / 2.0;
    batch.text(
        &footer,
        [x, origin[1] + panel_h() - FOOT_H + 6.0],
        INK,
        false,
    );

    let mouse = host.cursor();
    for hit in hits(index, list, state.page, origin) {
        if inside(hit.rect, mouse)
            && let Some(item) = shown(&hit.items)
            && let Some(stack) = stack_of(host, item)
        {
            let _ = batch.gui_tooltip(&[Text::literal(host.hover_name(&stack))], mouse);
        }
    }
}

fn slot_box(batch: &mut dyn DrawContext, at: [f32; 2]) {
    batch.fill([at[0] - 1.0, at[1] - 1.0, 18.0, 18.0], SLOT);
}

fn button(batch: &mut dyn DrawContext, rect: [f32; 4], label: &str) {
    batch.fill(rect, BUTTON);
    batch.text(label, [rect[0] + 4.0, rect[1] + 2.0], INK, false);
}

/// Clicks on the screen: tabs, pages, "?", and items (left: what makes it, right: what uses it).
pub fn screen_mouse_button_pressed_pre(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    let p = event.screen.mouse;
    if !over(p) {
        return Flow::Continue;
    }
    let guard = lock(&INDEX);
    let (Some(index), Some(view)) = (guard.as_ref(), current_view()) else {
        return Flow::Cancel;
    };
    let Some(state) = shown_state(index, &view) else {
        return Flow::Cancel;
    };
    let origin = origin(*lock(&WINDOW));
    let len = state.tabs.len();
    let list = &state.tabs[state.tab].1;
    let pages = model::pages(list.len());

    if inside(tab_prev(origin), p) {
        update_view(|v| (v.tab, v.page) = (step(state.tab, len, -1), 0));
    } else if inside(tab_next(origin), p) {
        update_view(|v| (v.tab, v.page) = (step(state.tab, len, 1), 0));
    } else if inside(page_prev(origin), p) {
        update_view(|v| v.page = step(state.page, pages, -1));
    } else if inside(page_next(origin), p) {
        update_view(|v| v.page = step(state.page, pages, 1));
    } else {
        for (n, &r) in list
            .iter()
            .skip(state.page * PER_PAGE)
            .take(PER_PAGE)
            .enumerate()
        {
            let recipe = &index.recipes[r];
            if !recipe.id.is_empty() && inside(overlay_rect(origin, n), p) {
                *lock(&FILL) = Some((recipe.id.clone(), event.modifiers & 1 != 0));
                close();
                return Flow::Cancel;
            }
        }
        let want = if event.button == 1 {
            Want::Using
        } else {
            Want::Making
        };
        for hit in hits(index, list, state.page, origin) {
            if inside(hit.rect, p)
                && let Some(item) = shown(&hit.items)
            {
                let item = item.clone();
                drop(guard);
                look(host, item, want);
                return Flow::Cancel;
            }
        }
        return Flow::Cancel;
    }
    Flow::Cancel
}

/// Whether `at` is on the view.
pub fn over(at: [f32; 2]) -> bool {
    let [x, y] = origin(*lock(&WINDOW));
    viewing() && inside([x, y, PANEL_W, panel_h()], at)
}

/// Backspace goes back one view, or closes the first; Escape and the inventory key close; R and U look up the item
/// under the pointer.
pub fn key(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> bool {
    match event.key {
        "key.keyboard.backspace" => {
            lock(&VIEWS).pop();
            return true;
        }
        "key.keyboard.escape" | "key.keyboard.e" => {
            // shortcut: E is taken as the inventory key, a changed binding is not read.
            close();
            return true;
        }
        _ => {}
    }
    if !over(event.screen.mouse) {
        return false;
    }
    let want = if host.key_mapping_matches(MOD, "recipe", event.key, event.modifiers) {
        Want::Making
    } else if host.key_mapping_matches(MOD, "usage", event.key, event.modifiers) {
        Want::Using
    } else {
        return true;
    };
    let item = lock(&INDEX).as_ref().and_then(|index| {
        let state = shown_state(index, &current_view()?)?;
        let list = &state.tabs[state.tab].1;
        let hits = hits(index, list, state.page, origin(*lock(&WINDOW)));
        let hit = hits
            .iter()
            .find(|hit| inside(hit.rect, event.screen.mouse))?;
        shown(&hit.items).cloned()
    });
    if let Some(item) = item {
        look(host, item, want);
    }
    true
}

/// Fills the grid with the recipe clicked, on the tick, where the host can write.
pub fn fill(host: &mut dyn ClientHost) {
    let wanted = lock(&FILL).take();
    if let Some((recipe, max)) = wanted {
        host.transfer_recipe_id(&recipe, max);
    }
}

/// Reads the client's recipes of every type, and the fuels, again when the server's arrive.
pub fn rebuild(host: &dyn ClientHost) {
    let mut recipes = Vec::new();
    for kind in host.recipe_types().iter() {
        for recipe in host.recipes_of_type(kind).iter() {
            match read(host, recipe) {
                Some(recipe) => recipes.push(recipe),
                None => log::warn!(
                    "not_enough_items: recipe {} cannot be read, skipped",
                    recipe.id
                ),
            }
        }
    }
    for id in host.item_ids() {
        let Some(key) = host.item_key(&id) else {
            continue;
        };
        if let Some(ticks) = host.item_burn_time(key).filter(|t| *t > 0) {
            recipes.push(model::Recipe::fuel(&key.id(host), ticks as u32));
        }
    }
    recipes.extend(nei::brewing::recipes());
    *lock(&INDEX) = Some(Index::new(recipes));
}

/// One recipe as the model holds it; None when an ingredient has no item to show.
fn read(host: &dyn ClientHost, recipe: &mod_api::Recipe) -> Option<model::Recipe> {
    let alternatives: Vec<Vec<String>> = recipe.ingredients.iter().map(alternatives).collect();
    if alternatives.iter().any(Vec::is_empty) {
        return None;
    }
    let result = recipe
        .results
        .first()
        .map(|s| (seen(host, s).item, s.count()));
    let result_potion = recipe.results.first().and_then(potion_of);
    let shaped = (recipe.kind == "minecraft:crafting_shaped")
        .then(|| shaped_slots(recipe, &alternatives))
        .flatten();
    let (width, slots) = match shaped {
        Some(grid) => grid,
        None => {
            let width = if model::Layout::of(&recipe.kind) == Layout::Grid {
                3
            } else {
                1
            };
            // shortcut: a mod's grid of more than 9 ingredients shows its first 9, upgrade: a scrolled grid
            let slots = alternatives
                .into_iter()
                .take(9)
                .map(|items| model::Slot {
                    items,
                    potion: None,
                })
                .collect();
            (width, slots)
        }
    };
    Some(model::Recipe {
        id: recipe.id.clone(),
        kind: recipe.kind.clone(),
        width,
        slots,
        result,
        result_potion,
        time: recipe.cooking_time,
        experience: recipe.experience,
    })
}

/// The alternatives of an ingredient, in the game's order (its tag already expanded to items).
fn alternatives(ingredient: &Ingredient) -> Vec<String> {
    if !ingredient.order.is_empty() {
        return ingredient.order.clone();
    }
    let mut items: Vec<String> = ingredient.items.iter().cloned().collect();
    items.sort();
    items
}

/// A shaped recipe's grid from its pattern: the game lists only the filled cells, row by row.
fn shaped_slots(
    recipe: &mod_api::Recipe,
    alternatives: &[Vec<String>],
) -> Option<(usize, Vec<model::Slot>)> {
    let rows: Vec<&str> = recipe
        .json
        .get("pattern")?
        .as_array()?
        .iter()
        .map(|r| r.as_str())
        .collect::<Option<_>>()?;
    let width = rows.iter().map(|r| r.chars().count()).max()?;
    let mut filled = alternatives.iter();
    let mut slots = Vec::with_capacity(width * rows.len());
    for row in &rows {
        for col in 0..width {
            match row.chars().nth(col) {
                Some(c) if c != ' ' => slots.push(model::Slot {
                    items: filled.next()?.clone(),
                    potion: None,
                }),
                _ => slots.push(model::Slot::default()),
            }
        }
    }
    filled.next().is_none().then_some((width, slots))
}
