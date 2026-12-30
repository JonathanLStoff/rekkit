//! The Thaumonomicon's window: the research map (`GuiResearchWindow`), and which research's pages are open over it.
//! The map's rules are in `tc::thaumonomicon_map`. Client only.
//!
//! - The book opens the map with [`open`].
//! - A click on a finished research opens its pages: [`page`] names it from then on, and this module draws nothing
//!   and leaves the mouse alone. The pages' own module draws them. Escape there goes back to the map, from here.

use super::research_popup::take_last_learnt;
use crate::glue::named_item::{first_of, named_item};
use crate::glue::research::{client_known, list};
use mod_api::text::TextStyle;
use mod_api::*;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Instant;
use tc::MOD_ID;
use tc::research::book::lang_key;
use tc::research::entry::{Entry, Icon};
use tc::research_popup::{ICON_SIZE, icon_part};
use tc::thaumonomicon_map::{self as map, Limits, Map, Tip};

const WINDOW: &str = "thaumrust_3:gui/gui_research";
const BACKGROUND: &str = "thaumrust_3:gui/gui_researchback";
/// The background's picture has 4 pixels to a unit of the original's.
const BACKGROUND_SCALE: i32 = 4;
const ICONS: &str = "thaumrust_3:gui/ss_research";
/// The enchanting table's letters.
const GALACTIC: &str = "minecraft:alt";
/// Behind any window of the original's time, from top to bottom.
const DIMMED: [u32; 2] = [0xC010_1010, 0xD010_1010];

const ESCAPE: &str = "key.keyboard.escape";
/// The inventory key closes the window too. The engine does not tell a mod which one it is: the default.
const INVENTORY: &str = "key.keyboard.e";
const LEFT: i32 = 0;

struct Window {
    map: Map,
    /// The left mouse button is down.
    held: bool,
    page: Option<&'static Entry>,
    /// Its top left corner when it was last drawn: the mouse hooks are not told the size of the GUI.
    origin: Option<[i32; 2]>,
}

impl Window {
    /// The mouse from the window's corner, while the map is up and was drawn.
    fn mouse(&self, mouse: [f32; 2]) -> Option<[i32; 2]> {
        let origin = self.origin.filter(|_| self.page.is_none())?;
        Some(mouse_in(origin, mouse))
    }
}

struct State {
    /// Asked for since the last tick.
    opening: bool,
    closing: bool,
    window: Option<Window>,
    /// The column and row at which the map was closed.
    last: [i32; 2],
}

static STATE: Mutex<State> = Mutex::new(State {
    opening: false,
    closing: false,
    window: None,
    last: map::FIRST_CELL,
});
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

pub fn register(_r: &mut dyn Registrar) {}

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now_ms() -> u64 {
    START.elapsed().as_millis() as u64
}

fn is_open(host: &dyn ClientHost) -> bool {
    host.mod_screen() == Some(MOD_ID)
}

impl State {
    /// The map goes away, for the pages or for good. What was learnt while it was open does not move it.
    fn leave_map(&mut self) {
        if let Some(window) = &self.window {
            self.last = window.map.cell();
            take_last_learnt();
        }
    }
}

/// Opens the map at the next client tick, at the research finished last or else where it was closed.
pub fn open() {
    state().opening = true;
}

/// The research whose pages are open.
pub fn page() -> Option<&'static Entry> {
    state().window.as_ref()?.page
}

/// The host is never called with the state locked: opening a screen runs hooks.
pub fn client_tick(host: &mut dyn ClientHost) {
    let (opening, closing) = {
        let mut state = state();
        (
            std::mem::take(&mut state.opening),
            std::mem::take(&mut state.closing),
        )
    };
    if closing {
        host.mod_screen_close(MOD_ID);
    }
    let shown = is_open(host);
    if !shown {
        let mut state = state();
        if state.window.as_ref().is_some_and(|w| w.page.is_none()) {
            state.leave_map();
        }
        state.window = None;
    }
    if opening && !shown {
        let limits = Limits::new(list(host).bounds());
        if host.mod_screen_open(MOD_ID) {
            let mut state = state();
            let cell = take_last_learnt().unwrap_or(state.last);
            state.window = Some(Window {
                map: Map::open(limits, cell),
                held: false,
                page: None,
                origin: None,
            });
        }
    } else if let Some(window) = &mut state().window
        && window.page.is_none()
    {
        window.map.tick();
    }
}

/// The window's top left corner in a GUI of this size.
fn origin([width, height]: [f32; 2]) -> [i32; 2] {
    [
        (width as i32 - map::SIZE[0]) / 2,
        (height as i32 - map::SIZE[1]) / 2,
    ]
}

/// The mouse from the window's corner, in whole pixels.
fn mouse_in(origin: [i32; 2], mouse: [f32; 2]) -> [i32; 2] {
    [0, 1].map(|axis| mouse[axis].floor() as i32 - origin[axis])
}

pub fn mouse_pressed(host: &dyn ClientHost, event: &ScreenMouseButtonPressedPreEvent<'_>) -> bool {
    if !is_open(host) {
        return false;
    }
    let (list, known) = (list(host), client_known());
    let mut state = state();
    let Some(window) = &mut state.window else {
        return false;
    };
    let Some(mouse) = window.mouse(event.screen.mouse) else {
        return false;
    };
    let nodes = map::nodes(&list, &known, window.map.offset(1.0), now_ms());
    let pointed = map::pointed(&nodes, mouse);
    if let Some(entry) = pointed.filter(|entry| known.contains(entry.key)) {
        // Every entry has pages, which the tests of `tc::research::book` prove. Any button opens them.
        window.page = Some(entry);
        state.leave_map();
    } else if event.button == LEFT {
        window.held = true;
        window.map.drag(mouse);
    }
    true
}

/// The mouse moved with a button down.
pub fn mouse_dragged(host: &dyn ClientHost, screen: &ScreenView<'_>) -> bool {
    if !is_open(host) {
        return false;
    }
    let mut state = state();
    let Some(window) = &mut state.window else {
        return false;
    };
    let Some(mouse) = window.mouse(screen.mouse) else {
        return false;
    };
    if window.held {
        window.map.drag(mouse);
    }
    true
}

pub fn mouse_released(
    host: &dyn ClientHost,
    event: &ScreenMouseButtonReleasedPreEvent<'_>,
) -> bool {
    // A quick drag may end before the next frame.
    let ours = mouse_dragged(host, event.screen);
    if event.button == LEFT
        && let Some(window) = &mut state().window
    {
        window.held = false;
        window.map.release();
    }
    ours
}

/// Escape and the inventory key go back from the pages to the map, and close the map.
pub fn key_pressed(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> bool {
    if !is_open(host) || ![ESCAPE, INVENTORY].contains(&event.key) {
        return false;
    }
    let mut state = state();
    let Some(window) = &mut state.window else {
        return false;
    };
    // A key held down counts once.
    if !event.repeat {
        if window.page.take().is_some() {
            window.map = window.map.reopened();
            window.held = false;
        } else {
            state.closing = true;
        }
    }
    true
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if !is_open(host) {
        return;
    }
    let origin = origin(event.draw.size());
    let mouse = mouse_in(origin, event.screen.mouse);
    let (limits, offset) = {
        let mut state = state();
        let Some(window) = &mut state.window else {
            return;
        };
        if window.page.is_some() {
            return;
        }
        window.origin = Some(origin);
        if window.held {
            window.map.drag(mouse);
        }
        let offset = window.map.offset(event.screen.partial_tick);
        (window.map.limits(), offset)
    };
    let (list, known, now) = (list(host), client_known(), now_ms());
    let draw = &mut *event.draw;
    let place = |[x, y]: [i32; 2]| [(origin[0] + x) as f32, (origin[1] + y) as f32];
    let area = |[x, y, width, height]: [i32; 4]| {
        let [x, y] = place([x, y]);
        [x, y, width as f32, height as f32]
    };

    let [width, height] = draw.size();
    draw.fill_gradient([0.0, 0.0, width, height], DIMMED[0], DIMMED[1]);

    let view = area(map::VIEW);
    let clipped = draw.push_clip(view).is_ok();
    let part = limits.background(offset);
    let part = part.map(|unit| (unit * BACKGROUND_SCALE) as f32);
    draw.sprite(BACKGROUND, part, view, None);
    for line in map::lines(&list, &known, offset, now) {
        for piece in line.pieces().into_iter().filter(|piece| piece[3] > 0) {
            draw.fill(area(piece), line.color);
        }
    }
    let nodes = map::nodes(&list, &known, offset, now);
    for node in &nodes {
        let [x, y] = node.frame_at();
        let size = map::FRAME_SIZE;
        for [u, v] in node.frames() {
            let part = [u as f32, v as f32, size as f32, size as f32];
            draw.sprite(
                WINDOW,
                part,
                area([x, y, size, size]),
                Some(node.frame_tint),
            );
        }
        let [x, y] = place(node.icon_at());
        match node.entry.icon {
            Icon::Item(_) => {
                if let Some(stack) = icon_item(host, node.entry) {
                    draw.gui_draw_item_tinted(&stack, [x, y], None, node.item_tint);
                }
            }
            Icon::Index(index) => {
                let to = [x, y, ICON_SIZE, ICON_SIZE];
                draw.sprite(ICONS, icon_part(index), to, Some(node.icon_tint));
            }
        }
    }
    if clipped && let Err(error) = draw.pop_clip() {
        log::error!("the research map's clip was not closed: {error:?}");
    }

    let [width, height] = map::SIZE;
    let whole = [0.0, 0.0, width as f32, height as f32];
    draw.sprite(WINDOW, whole, area([0, 0, width, height]), None);

    if let Some(entry) = map::pointed(&nodes, mouse) {
        let tip = Tip::new(&list, &known, entry);
        let at = [0, 1].map(|axis| origin[axis] + mouse[axis] + Tip::AT[axis]);
        draw_tip(host, draw, entry, tip, at);
    }
}

/// The item that stands for a research. The nuggets of a metal are those of a mod that is there.
pub fn icon_item(host: &dyn ClientHost, entry: &Entry) -> Option<ItemStack> {
    let Icon::Item(id) = entry.icon else {
        return None;
    };
    let item = named_item(host, id).or_else(|| {
        let mut tags = map::icon_tags(entry.needs?).into_iter();
        tags.find_map(|tag| first_of(host, tag))
    });
    ItemStack::new(item?, 1)
}

fn letters(text: String, galactic: bool) -> Text {
    let mut style = TextStyle::default();
    if galactic {
        style.font = Some(GALACTIC.to_owned());
    }
    Text::literal(text).with_style(style)
}

fn draw_tip(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    entry: &Entry,
    tip: Tip,
    [x, y]: [i32; 2],
) {
    let text = |part: &str, english: &str| {
        let text = host.translate(&lang_key(entry.key, part));
        letters(text.unwrap_or_else(|| english.to_owned()), tip.galactic)
    };
    let name = text("name", entry.name());
    let popup_text = text("popup", entry.popup_text());
    let width_of = |text| host.text_width(text).unwrap_or(0);
    let width = tip.width(width_of(&name), width_of(&popup_text));
    let body = if tip.popup_text {
        popup_text
    } else {
        letters(Tip::MISSING.to_owned(), false)
    };
    let body = host.text_split(&body, width).unwrap_or_default();
    // An empty text takes a line too.
    let lines = body.len().max(1) as i32;

    let [left, top, wide, high] = tip.area(width, lines);
    let around = [x + left, y + top, wide, high].map(|part| part as f32);
    draw.fill(around, Tip::BACKGROUND);
    let line = |text, down, color, shadow| GuiDraw::Text {
        text,
        x,
        y: y + down,
        color,
        shadow,
    };
    let mut texts: Vec<GuiDraw> = (0..)
        .zip(body)
        .map(|(row, text)| {
            let down = Tip::TEXT_DOWN + row * Tip::LINE;
            line(text, down, tip.text_color, false)
        })
        .collect();
    if tip.completed {
        let text = letters(Tip::COMPLETED.to_owned(), false);
        let down = Tip::completed_down(lines);
        texts.push(line(text, down, Tip::COMPLETED_COLOR, true));
    }
    texts.push(line(name, 0, tip.name_color, true));
    if let Err(error) = draw.gui_paint(&texts) {
        log::error!(
            "the text on research {} was not drawn: {error:?}",
            entry.key
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_is_in_the_middle() {
        assert_eq!(origin([427.0, 240.0]), [85, 5]);
        assert_eq!(mouse_in([85, 5], [194.9, 103.2]), [109, 98]);
    }
}
