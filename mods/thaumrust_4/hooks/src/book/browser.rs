use super::pages::{self, Hover};
use super::{ID, State, Ui, ticks};
use crate::knowledge;
use mod_api::*;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicUsize, Ordering};
use tc::research::{Book, Entry};
use tc::save::Knowledge;

const PANE: [f32; 2] = [256.0, 230.0];
const VIEW: [f32; 4] = [8.0, 17.0, 224.0, 196.0];
const ORIGIN: [f32; 2] = [16.0, 17.0];
const CELL: f32 = 24.0;
const NODE: f32 = 26.0;
const ICON: f32 = 16.0;
const TAB: f32 = 24.0;
const MAX_TABS: usize = 9;
const TEX_PANE: &str = "thaumrust_4:gui/book_browser";
const TEX_PAGES: &str = "thaumrust_4:gui/book_pages";
const TEX_MARKS: &str = "thaumrust_4:gui/book_marks";
const ROUND: [f32; 4] = [0.0, 0.0, 26.0, 26.0];
const SQUARE: [f32; 4] = [26.0, 0.0, 26.0, 26.0];
const HIDDEN: [f32; 4] = [52.0, 0.0, 26.0, 26.0];
const TAB_FRAME: [f32; 4] = [0.0, 26.0, 24.0, 24.0];
const TAB_SELECTED: [f32; 4] = [24.0, 26.0, 24.0, 24.0];
const LINE_KNOWN: u32 = 0xFF10_1010;
const LINE_OPEN: u32 = 0xFF00_FF00;
const WHITE: u32 = 0xFFFF_FFFF;
const GREY: u32 = 0xFF80_8080;
const PALE: u32 = 0xFFCC_CCCC;
const RED: u32 = 0xFFFF_6060;
const INK: u32 = 0xFF2B_1B0E;

fn inside(at: [f32; 2], [x, y, w, h]: [f32; 4]) -> bool {
    at[0] >= x && at[0] < x + w && at[1] >= y && at[1] < y + h
}

fn shade(v: f32) -> u32 {
    let c = (v.clamp(0.0, 1.0) * 255.0) as u32;
    0xFF00_0000 | (c << 16) | (c << 8) | c
}

static SHEETS: AtomicUsize = AtomicUsize::new(0);

fn text(host: &dyn ClientHost, key: &str) -> String {
    host.text_string(&Text::translate(key, vec![]))
        .unwrap_or_default()
}

fn categories() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for entry in knowledge::book().entries() {
        if !out.contains(&entry.category) {
            out.push(entry.category.clone());
        }
    }
    out
}

fn current(ui: &Ui) -> String {
    categories().get(ui.category).cloned().unwrap_or_default()
}

fn members(name: &str) -> impl Iterator<Item = &'static Entry> + '_ {
    knowledge::book()
        .entries()
        .iter()
        .filter(move |e| e.category == name)
}

fn bounds(name: &str) -> [f32; 4] {
    let (mut c0, mut c1, mut r0, mut r1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for e in members(name) {
        c0 = c0.min(e.column);
        c1 = c1.max(e.column);
        r0 = r0.min(e.row);
        r1 = r1.max(e.row);
    }
    if c0 > c1 {
        return [0.0; 4];
    }
    let (c0, c1, r0, r1) = (
        c0 as f32 * CELL,
        c1 as f32 * CELL,
        r0 as f32 * CELL,
        r1 as f32 * CELL,
    );
    [c0 - 85.0, c1 - 113.0, r0 - 112.0, r1 - 62.0]
}

pub fn pan(ui: &mut Ui, by: [f32; 2]) {
    let b = bounds(&current(ui));
    ui.scroll[0] = (ui.scroll[0] - by[0]).max(b[0]).min(b[1]);
    ui.scroll[1] = (ui.scroll[1] - by[1]).max(b[2]).min(b[3]);
}

fn shown(e: &Entry, know: &Knowledge, book: &Book) -> bool {
    if know.research.contains(&e.key) {
        return true;
    }
    let revealed = know.research.contains(&format!("@{}", e.key));
    !e.flags.virtual_entry
        && !e.flags.concealed
        && (!e.flags.hidden || revealed)
        && (!e.flags.secondary || book.can_unlock(&e.key, know))
}

fn node_at(pane: [f32; 2], scroll: [f32; 2], e: &Entry) -> [f32; 2] {
    [
        pane[0] + ORIGIN[0] + e.column as f32 * CELL - scroll[0],
        pane[1] + ORIGIN[1] + e.row as f32 * CELL - scroll[1],
    ]
}

fn view(pane: [f32; 2]) -> [f32; 4] {
    [pane[0] + VIEW[0], pane[1] + VIEW[1], VIEW[2], VIEW[3]]
}

fn stack_for(host: &dyn ClientHost, icon: &str) -> Option<ItemStack> {
    let id = if icon.contains(':') {
        icon.to_owned()
    } else {
        format!("{ID}:{icon}")
    };
    let key = host.item_key(&Identifier::parse(&id).ok()?)?;
    Some(ItemStack::of(key))
}

fn cat_icon(name: &str) -> String {
    let all: Vec<&Entry> = members(name).collect();
    all.iter()
        .find(|e| e.key == name)
        .or(all.first())
        .map(|e| e.icon.clone())
        .unwrap_or_default()
}

pub fn press(ui: &mut Ui, at: [f32; 2]) -> Option<String> {
    if let State::Pages(_, left) = &mut ui.state {
        let y = at[1] - ui.pane[1] - 24.0;
        let x = at[0] - ui.pane[0];
        if (150.0..181.0).contains(&y) {
            if x > 200.0 && *left + 2 < SHEETS.load(Ordering::Relaxed) {
                *left += 2;
            } else if x < 56.0 {
                *left = left.saturating_sub(2);
            }
        }
        return None;
    }
    let pane = ui.pane;
    let cats = categories();
    for (i, cat) in cats.iter().enumerate().take(MAX_TABS) {
        if inside(at, [pane[0] - TAB, pane[1] + i as f32 * TAB, TAB, TAB]) {
            ui.category = i;
            let b = bounds(cat);
            ui.scroll = [b[0], b[2]];
            return None;
        }
    }
    if !inside(at, view(pane)) {
        return None;
    }
    let know = knowledge::mine()?;
    let book = knowledge::book();
    let name = current(ui);
    let scroll = ui.scroll;
    let hit = members(&name)
        .filter(|e| shown(e, &know, book))
        .find(|e| inside(at, frame_rect(node_at(pane, scroll, e))))?;
    if know.research.contains(&hit.key) {
        ui.state = State::Pages(hit.key.clone(), 0);
        None
    } else if book.can_unlock(&hit.key, &know) {
        Some(hit.key.clone())
    } else {
        None
    }
}

pub fn paint(host: &dyn ClientHost, draw: &mut dyn DrawContext, ui: &mut Ui, mouse: [f32; 2]) {
    let [width, height] = draw.size();
    let pane = [
        ((width - PANE[0]) / 2.0).floor(),
        ((height - PANE[1]) / 2.0).floor(),
    ];
    ui.pane = pane;
    if let State::Pages(key, left) = &ui.state {
        paint_pages(host, draw, pane, mouse, key, *left);
        return;
    }
    let Some(know) = knowledge::mine() else {
        return;
    };
    let book = knowledge::book();
    let cats = categories();
    let name = current(ui);
    draw.sprite(
        TEX_PANE,
        [0.0, 0.0, PANE[0], PANE[1]],
        [pane[0], pane[1], PANE[0], PANE[1]],
        None,
    );

    for (i, cat) in cats.iter().enumerate().take(MAX_TABS) {
        let at = [pane[0] - TAB, pane[1] + i as f32 * TAB];
        let frame = if i == ui.category {
            TAB_SELECTED
        } else {
            TAB_FRAME
        };
        draw.sprite(TEX_MARKS, frame, [at[0], at[1], TAB, TAB], None);
        if let Some(stack) = stack_for(host, &cat_icon(cat)) {
            draw.item_stack(&stack, [at[0] + 4.0, at[1] + 4.0], ICON);
        }
        if inside(mouse, [at[0], at[1], TAB, TAB]) {
            tooltip(
                draw,
                mouse,
                &[(text(host, &format!("research.{ID}.category.{cat}")), WHITE)],
            );
        }
    }

    let viewport = view(pane);
    let _ = draw.push_clip(viewport);
    let pulse = ((ticks() as f32 / 12.0) * TAU).sin() * 0.25 + 0.75;
    let visible: Vec<&Entry> = members(&name).filter(|e| shown(e, &know, book)).collect();
    for e in &visible {
        let at = node_at(pane, ui.scroll, e);
        for parent in &e.parents {
            let Some(p) = book.get(parent) else {
                continue;
            };
            if !visible.iter().any(|v| v.key == p.key) {
                continue;
            }
            let colour = if know.research.contains(&e.key) && know.research.contains(&p.key) {
                LINE_KNOWN
            } else if book.can_unlock(&e.key, &know) && know.research.contains(&p.key) {
                LINE_OPEN
            } else {
                continue;
            };
            let from = node_at(pane, ui.scroll, p).map(|v| v + NODE / 2.0);
            let to = at.map(|v| v + NODE / 2.0);
            let steps =
                ((to[0] - from[0]).abs().max((to[1] - from[1]).abs()) / 2.0).max(1.0) as usize;
            for s in 0..=steps {
                let t = s as f32 / steps as f32;
                let x = from[0] + (to[0] - from[0]) * t;
                let y = from[1] + (to[1] - from[1]) * t;
                draw.fill([x - 1.0, y - 1.0, 3.0, 3.0], colour);
            }
        }
    }
    let mut hovered = None;
    for e in &visible {
        let at = node_at(pane, ui.scroll, e);
        let known = know.research.contains(&e.key);
        let open = !known && book.can_unlock(&e.key, &know);
        let tint = if known {
            None
        } else if open {
            Some(shade(pulse))
        } else {
            Some(shade(0.3))
        };
        let frame = if e.flags.round {
            ROUND
        } else if e.flags.hidden {
            HIDDEN
        } else {
            SQUARE
        };
        draw.sprite(
            TEX_MARKS,
            frame,
            [at[0] - 2.0, at[1] - 2.0, NODE, NODE],
            tint,
        );
        if let Some(stack) = stack_for(host, &e.icon) {
            draw.item_stack(&stack, [at[0] + 3.0, at[1] + 3.0], ICON);
        }
        if inside(mouse, frame_rect(at)) && inside(mouse, viewport) {
            hovered = Some((*e, known, open));
        }
    }
    let _ = draw.pop_clip();

    if let Some((e, known, open)) = hovered {
        let title_colour = if known || open { WHITE } else { GREY };
        let mut lines = vec![
            (
                text(host, &format!("research.{ID}.{}.title", e.key)),
                title_colour,
            ),
            (
                text(host, &format!("research.{ID}.{}.subtitle", e.key)),
                PALE,
            ),
        ];
        let missing: Vec<String> = e
            .parents
            .iter()
            .chain(&e.hidden_parents)
            .filter(|p| !know.research.contains(*p))
            .map(|p| text(host, &format!("research.{ID}.{p}.title")))
            .collect();
        if !missing.is_empty() {
            lines.push((format!("Missing: {}", missing.join(", ")), RED));
        } else if open {
            lines.push(("Ready to research".to_owned(), 0xFF00_FF00));
        }
        tooltip(draw, mouse, &lines);
    }
}

fn frame_rect(at: [f32; 2]) -> [f32; 4] {
    [at[0] - 2.0, at[1] - 2.0, NODE, NODE]
}

fn tooltip(draw: &mut dyn DrawContext, mouse: [f32; 2], lines: &[(String, u32)]) {
    let width = lines
        .iter()
        .map(|(line, _)| draw.text_width(line))
        .fold(0.0, f32::max)
        + 6.0;
    let height = lines.len() as f32 * 11.0 + 4.0;
    let x = mouse[0] + 6.0;
    let y = mouse[1] - 4.0;
    draw.fill([x - 3.0, y - 3.0, width, height], 0xC000_0000);
    for (i, (line, colour)) in lines.iter().enumerate() {
        draw.text(line, [x, y + i as f32 * 11.0], *colour, true);
    }
}

fn paint_pages(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    pane: [f32; 2],
    mouse: [f32; 2],
    key: &str,
    left: usize,
) {
    let origin = [pane[0], pane[1] + 24.0];
    draw.sprite(
        TEX_PAGES,
        [0.0, 0.0, 256.0, 181.0],
        [origin[0], origin[1], 256.0, 181.0],
        None,
    );
    let Some(entry) = knowledge::book().get(key) else {
        return;
    };
    let (hover, sheets) = pages::draw(draw, host, entry, left, origin, mouse);
    SHEETS.store(sheets, Ordering::Relaxed);
    if left > 0 {
        draw.text("<", [origin[0] + 18.0, origin[1] + 164.0], INK, false);
    }
    if left + 2 < sheets {
        draw.text(">", [origin[0] + 232.0, origin[1] + 164.0], INK, false);
    }
    let name = match hover {
        Some(Hover::Item(id)) => {
            let path = id.replace(':', ".");
            let item = text(host, &format!("item.{path}"));
            if item.starts_with("item.") {
                text(host, &format!("block.{path}"))
            } else {
                item
            }
        }
        Some(Hover::Research(key)) => text(host, &format!("research.{ID}.{key}.title")),
        None => return,
    };
    tooltip(draw, mouse, &[(name, WHITE)]);
}
