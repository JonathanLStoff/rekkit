use super::{Ctx, Plan, Table, key_of, stack_of};
use ex::crafting::{self, BLANK_PATTERN};
use ex::parts::{PARTS, PartKind};
use mod_api::client::widgets::{Button, Outcome, WidgetId, Widgets};
use mod_api::{ClientHost, Compound, ItemStack, ScreenDrawV2Event, Text};
use rekkit_hooks::machine;
use std::sync::{Mutex, PoisonError};

pub const BLOCK: &str = "tconstruct:stencil_table";
pub const BUTTON_BASE: i32 = 200;
const RESULT: usize = 0;
const BLANK: usize = 1;
const CHOICE_KEY: &str = "stencil_part";
const PER_PAGE: usize = 12;
const COLUMNS: usize = 2;
const WELL: [f32; 2] = [8.0, 16.0];
const CELL: [f32; 2] = [16.0, 10.0];
const BUTTON: [f32; 2] = [15.0, 9.0];
const NAV_PREV: [f32; 4] = [8.0, 3.0, 12.0, 10.0];
const NAV_NEXT: [f32; 4] = [22.0, 3.0, 12.0, 10.0];
const HIGHLIGHT: u32 = 0xFFFF_D700;

static PAGE: Mutex<usize> = Mutex::new(0);

static SENT: Mutex<Vec<i32>> = Mutex::new(Vec::new());

pub const TABLE: Table = Table {
    block: BLOCK,
    slots: 2,
    results: &[RESULT],
    inputs: &[BLANK],
    size: [176.0, 166.0],
    inventory: [8.0, 84.0],
    layout,
    accepts,
    plan,
};

fn layout() -> Vec<Option<[f32; 2]>> {
    vec![Some([125.0, 34.0]), Some([47.0, 34.0])]
}

fn accepts(slot: usize, id: &str, _: &[String]) -> bool {
    slot == BLANK && id == BLANK_PATTERN
}

fn pages() -> usize {
    PARTS.len().div_ceil(PER_PAGE)
}

fn current_page() -> usize {
    (*PAGE.lock().unwrap_or_else(PoisonError::into_inner)).min(pages() - 1)
}

pub fn choose(nbt: &mut Compound, button: i32) {
    let Some(index) = button
        .checked_sub(BUTTON_BASE)
        .and_then(|at| usize::try_from(at).ok())
    else {
        return;
    };
    if index < PARTS.len() {
        let _ = machine::put(nbt, CHOICE_KEY, &(index as i64));
    }
}

fn plan(items: &[Option<ItemStack>], slot: usize, ctx: &Ctx<'_>) -> Option<Plan> {
    if slot != RESULT {
        return None;
    }
    let blank = items.get(BLANK)?.as_ref()?;
    let index = usize::try_from(machine::get::<i64>(ctx.nbt, CHOICE_KEY)?).ok()?;
    let part = PARTS.get(index)?;
    Some(Plan {
        result: stack_of(&crafting::pattern_id(part), 1)?,
        inputs: vec![(BLANK, blank.clone().shrink(1))],
    })
}

enum Target {
    Part(usize),
    Prev,
    Next,
}

fn label(part: &PartKind) -> String {
    let words: Vec<&str> = part.id.split('_').collect();
    if words.len() == 1 {
        part.id.chars().take(2).collect()
    } else {
        words
            .iter()
            .filter_map(|w| w.chars().next())
            .take(3)
            .collect()
    }
}

fn offset(rect: [f32; 4], origin: [f32; 2]) -> [f32; 4] {
    [origin[0] + rect[0], origin[1] + rect[1], rect[2], rect[3]]
}

fn cell(k: usize, origin: [f32; 2]) -> [f32; 4] {
    [
        origin[0] + WELL[0] + CELL[0] * (k % COLUMNS) as f32,
        origin[1] + WELL[1] + CELL[1] * (k / COLUMNS) as f32,
        BUTTON[0],
        BUTTON[1],
    ]
}

fn build(origin: [f32; 2], page: usize) -> (Widgets, Vec<(WidgetId, Target)>) {
    let mut widgets = Widgets::new();
    let mut targets = Vec::new();
    let first = page * PER_PAGE;
    let last = (first + PER_PAGE).min(PARTS.len());
    for (index, part) in PARTS.iter().enumerate().take(last).skip(first) {
        let rect = cell(index - first, origin);
        let id = widgets.add_button(Button::new(rect, Text::literal(label(part))));
        targets.push((id, Target::Part(index)));
    }
    if page > 0 {
        let rect = offset(NAV_PREV, origin);
        let id = widgets.add_button(Button::new(rect, Text::literal("<")));
        targets.push((id, Target::Prev));
    }
    if page + 1 < pages() {
        let rect = offset(NAV_NEXT, origin);
        let id = widgets.add_button(Button::new(rect, Text::literal(">")));
        targets.push((id, Target::Next));
    }
    (widgets, targets)
}

fn open(host: &dyn ClientHost) -> bool {
    host.screen_menu()
        .and_then(|menu| menu.kind(host))
        .flatten()
        .is_some_and(|kind| &*kind == BLOCK)
}

fn chosen(host: &dyn ClientHost) -> Option<usize> {
    let menu = host.screen_menu()?;
    let stack = menu.slot(host, RESULT)??;
    let item = stack.item();
    PARTS
        .iter()
        .position(|part| key_of(&crafting::pattern_id(part)) == Some(item))
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
    if !open(host) {
        return;
    }
    let page = current_page();
    let origin = event.origin;
    if let Some(index) = chosen(host).filter(|index| index / PER_PAGE == page) {
        let [x, y, w, h] = cell(index % PER_PAGE, origin);
        event
            .draw
            .fill([x - 1.0, y - 1.0, w + 2.0, h + 2.0], HIGHLIGHT);
    }
    let (mut widgets, _) = build(origin, page);
    let _ = widgets.draw(event.draw, host, [f32::MIN; 2]);
}

pub fn press(host: &dyn ClientHost, at: [f32; 2], button: i32) -> bool {
    if !open(host) {
        return false;
    }
    let (mut widgets, targets) = build([0.0, 0.0], current_page());
    match widgets.mouse_pressed(host, at, button, 0) {
        Outcome::Ignored => false,
        Outcome::Pressed(id) => {
            let target = targets.iter().find(|(known, _)| *known == id);
            match target.map(|(_, target)| target) {
                Some(Target::Part(index)) => {
                    SENT.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(BUTTON_BASE + *index as i32);
                }
                Some(Target::Prev) => {
                    let mut page = PAGE.lock().unwrap_or_else(PoisonError::into_inner);
                    *page = current_page().saturating_sub(1);
                }
                Some(Target::Next) => {
                    let mut page = PAGE.lock().unwrap_or_else(PoisonError::into_inner);
                    *page = (current_page() + 1).min(pages() - 1);
                }
                None => {}
            }
            true
        }
        _ => true,
    }
}

pub fn flush(host: &mut dyn ClientHost) {
    let sent = std::mem::take(&mut *SENT.lock().unwrap_or_else(PoisonError::into_inner));
    if sent.is_empty() || !open(host) {
        return;
    }
    if let Some(menu) = host.screen_menu() {
        for button in sent {
            menu.click_button(host, button);
        }
    }
}
