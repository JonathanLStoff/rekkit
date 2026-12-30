//! The Thaumonomicon's open book (`GuiResearchRecipe`): the frame, the arrows, text pages and crucible pages, and the
//! click on an ingredient. Its rules are in `tc::thaumonomicon_pages`. Client only.
//!
//! `thaumonomicon_map` says which entry was opened and takes Escape. The pages for the other kinds of recipe belong
//! to `thaumonomicon_recipes`: its `register` hands their drawing over with [`draw_recipes_with`].

use super::thaumonomicon_map;
use crate::glue::client::aspect_icon::AspectIcon;
use crate::glue::named_item::named_item;
use crate::glue::{recipe_types, research};
use mod_api::text::TextStyle;
use mod_api::*;
use rekkit_hooks::{bridge, game};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;
use tc::MOD_ID;
use tc::aspects::aspect::Aspect;
use tc::research::book::{Kind, Page, english, lang_key};
use tc::research::entry::Entry;
use tc::thaumonomicon_pages::{self as rules, Book, Cycle, Turn, crucible, title};

const BOOK: &str = "thaumrust_3:gui/gui_researchbook";
const OVERLAY: &str = "thaumrust_3:gui/gui_researchbook_overlay";
/// Both pictures have 2 pixels to a unit of the original's.
const PICTURE_SCALE: i32 = 2;
/// The line over and under the name, in the book's picture.
const RULE: [i32; 2] = [24, 184];
/// Behind any window of the original's time, from top to bottom.
const DIMMED: [u32; 2] = [0xC010_1010, 0xD010_1010];
/// The narrow letters of the text pages, one line at 9 pixels.
const TEXT_FONT: &str = "minecraft:uniform";

/// Draws a page that is not text and not a crucible recipe.
pub type DrawRecipe = fn(&mut PageDraw<'_>, Kind, &str);

static RECIPES: OnceLock<DrawRecipe> = OnceLock::new();

struct Open {
    /// What the map opened. The book may show another one since, after a click on an ingredient.
    from: &'static Entry,
    book: Book,
    /// The pane's corner when it was last drawn: the mouse hooks are not told the size of the GUI.
    origin: Option<[i32; 2]>,
    /// The research of the ingredient under the mouse, and where the mouse was.
    reference: Option<([i32; 2], &'static Entry)>,
}

static OPEN: Mutex<Option<Open>> = Mutex::new(None);
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

pub fn register(_r: &mut dyn Registrar) {}

/// For `thaumonomicon_recipes::register`.
pub fn draw_recipes_with(draw: DrawRecipe) {
    // A second registration brings the same function.
    let _ = RECIPES.set(draw);
}

fn open_book() -> MutexGuard<'static, Option<Open>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Brings the book in line with what the map says is open; `None` while that is the map itself.
fn follow_map<'a>(host: &dyn ClientHost, open: &'a mut Option<Open>) -> Option<&'a mut Open> {
    let from = thaumonomicon_map::page().filter(|_| host.mod_screen() == Some(MOD_ID));
    let Some(from) = from else {
        *open = None;
        return None;
    };
    if open.as_ref().is_none_or(|open| open.from.key != from.key) {
        *open = Some(Open {
            from,
            book: Book::open(from),
            origin: None,
            reference: None,
        });
    }
    open.as_mut()
}

fn mouse_in(origin: [i32; 2], mouse: [f32; 2]) -> [i32; 2] {
    [0, 1].map(|axis| mouse[axis].floor() as i32 - origin[axis])
}

/// Call it only for a click the map did not take: the one that opens the book is not one on its pages.
pub fn mouse_pressed(host: &dyn ClientHost, event: &ScreenMouseButtonPressedPreEvent<'_>) -> bool {
    let turned = {
        let mut open = open_book();
        let Some(open) = follow_map(host, &mut open) else {
            return false;
        };
        let Some(origin) = open.origin else {
            return true;
        };
        let mouse = mouse_in(origin, event.screen.mouse);
        let reference = open.reference.take();
        if let Some(turn) = open.book.arrow(mouse) {
            open.book.turn(turn);
            true
        } else {
            if let Some((at, entry)) = reference
                && rules::on_icon(at, mouse)
            {
                open.book = Book::open(entry);
            }
            false
        }
    };
    if turned && let Some(at) = host.local_player().and_then(|p| p.entity().position(host)) {
        let (sound, volume, pitch) = rules::TURN_SOUND;
        let mut sound = SoundPlay::at(sound, SoundSource::Players, at);
        sound.volume = volume;
        sound.pitch = pitch;
        host.play_local_sound(&sound, 0);
    }
    true
}

pub fn draw(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let size = event.draw.size();
    let origin = rules::origin(size);
    let mouse = mouse_in(origin, event.screen.mouse);
    let now_ms = START.elapsed().as_millis() as u64;
    let book = {
        let mut open = open_book();
        let Some(open) = follow_map(host, &mut open) else {
            return;
        };
        open.origin = Some(origin);
        open.book.cycle.advance(now_ms);
        open.book
    };

    let draw = &mut *event.draw;
    draw.fill_gradient([0.0, 0.0, size[0], size[1]], DIMMED[0], DIMMED[1]);
    let [width, height] = rules::PANE;
    let whole = picture([0, 0, width, height]);
    draw.sprite(BOOK, whole, rules::book_area(size), None);

    let mut page = PageDraw {
        host,
        cycle: book.cycle,
        draw,
        origin,
        corner: [0, 0],
        mouse,
        tip: Vec::new(),
        reference: None,
    };
    if book.has_title() {
        page.entry_name(book.entry);
    }
    for (corner, content) in book.shown() {
        page.page(corner, content);
    }
    page.arrows(&book, now_ms / 50);
    page.show_tip(event.screen.mouse);

    let reference = page.reference.map(|entry| (mouse, entry));
    if let Some(open) = &mut *open_book() {
        open.reference = reference;
    }
}

/// A part of a picture, given in the original's units.
fn picture(part: [i32; 4]) -> [f32; 4] {
    part.map(|unit| (unit * PICTURE_SCALE) as f32)
}

/// What a page is drawn with. Places are from the page's corner; a recipe page has it at `rules::RECIPE_AT`, as the
/// original's `x + start` and `y`.
pub struct PageDraw<'a> {
    pub host: &'a dyn ClientHost,
    /// Which of a list of alternatives to show.
    pub cycle: Cycle,
    pub draw: &'a mut dyn DrawContext,
    origin: [i32; 2],
    corner: [i32; 2],
    /// From the pane's corner.
    mouse: [i32; 2],
    /// Drawn last, over both pages.
    tip: Vec<Text>,
    reference: Option<&'static Entry>,
}

impl PageDraw<'_> {
    /// A place on the page in the whole GUI, for `draw`.
    pub fn place(&self, at: [i32; 2]) -> [f32; 2] {
        [0, 1].map(|axis| (self.origin[axis] + self.corner[axis] + at[axis]) as f32)
    }

    /// The mouse is on the 16 x 16 icon at this place.
    pub fn is_pointed(&self, at: [i32; 2]) -> bool {
        let at = [0, 1].map(|axis| self.corner[axis] + at[axis]);
        rules::on_icon(at, self.mouse)
    }

    /// The line at the top of a recipe page.
    pub fn heading(&mut self, text: &str) {
        let left = rules::HEADING_MIDDLE - self.draw.text_width(text) as i32 / 2;
        self.line(text, [left, 0]);
    }

    /// A line in the colour of headings.
    pub fn line(&mut self, text: &str, at: [i32; 2]) {
        let at = self.place(at);
        self.draw.text(text, at, rules::HEADING_COLOR, false);
    }

    /// A part `[x, y, width, height]` of the overlay picture in the original's units, at double size.
    pub fn overlay(&mut self, part: [i32; 4], at: [i32; 2]) {
        let [x, y] = self.place(at);
        let [width, height] = [part[2], part[3]].map(|length| (length * 2) as f32);
        self.draw
            .sprite(OVERLAY, picture(part), [x, y, width, height], None);
    }

    /// A recipe's result, with its count and tooltip.
    pub fn result(&mut self, stack: &ItemStack, at: [i32; 2]) {
        let to = self.place(at);
        self.draw.gui_draw_item_with(stack, to, None);
        if self.is_pointed(at) {
            self.tip = self.item_tip(stack);
        }
    }

    /// An ingredient, without its count. One that a recipe of the mod makes leads to that recipe's research: like the
    /// original, also when the reader has not finished it.
    pub fn ingredient(&mut self, stack: &ItemStack, at: [i32; 2]) {
        let to = self.place(at);
        self.draw.item_stack(stack, to, 16.0);
        if !self.is_pointed(at) {
            return;
        }
        self.tip = self.item_tip(stack);
        let book = recipe_types::client_book(self.host);
        let key = book.reference_of(&stack.item().id(self.host)).to_owned();
        if let Some(entry) = research::list(self.host).get(&key) {
            self.tip.push(click_hint());
            self.reference = Some(entry);
        }
    }

    /// Shows an aspect's name and meaning at the mouse, over both pages.
    pub fn aspect_tip(&mut self, aspect: Aspect) {
        self.tip = aspect_lines(aspect);
    }

    /// Shows a name at the mouse, over both pages.
    pub fn name_tip(&mut self, name: Text) {
        self.tip = tip_lines([name]);
    }

    fn item_tip(&self, stack: &ItemStack) -> Vec<Text> {
        let advanced = self.host.gui_options().advanced_item_tooltips;
        let lines = ItemResource::of(stack).tooltip(self.host, advanced, false);
        let lines = lines.unwrap_or_default().into_iter();
        let texts = lines.filter_map(|line| match line {
            TooltipElement::Text(text, color) => Some(coloured(text, color)),
            TooltipElement::Image(_) => None,
        });
        tip_lines(texts)
    }

    fn page(&mut self, corner: [i32; 2], page: &Page) {
        let from = match page {
            Page::Text(_) => rules::TEXT_AT,
            _ => rules::RECIPE_AT,
        };
        self.corner = [0, 1].map(|axis| corner[axis] + from[axis]);
        match (page, page.recipe()) {
            (Page::Text(key), _) => self.text_page(key),
            (Page::Crucible(key), _) => self.crucible_page(key),
            (_, Some((kind, key))) => {
                if let Some(draw) = RECIPES.get() {
                    draw(self, kind, key);
                }
            }
            (_, None) => {}
        }
    }

    fn entry_name(&mut self, entry: &Entry) {
        self.corner = [0, 0];
        for [x, y, width, height] in title::RULES {
            let [left, top] = self.place([x, y]);
            let part = picture([RULE[0], RULE[1], width, height]);
            let to = [left, top, width as f32, height as f32];
            self.draw.sprite(BOOK, part, to, None);
        }
        let name = self.host.translate(&lang_key(entry.key, "name"));
        let name = name.unwrap_or_else(|| entry.name().to_owned());
        let ([x, y], scale) = title::place(self.draw.text_width(&name) as i32);
        let [left, top] = self.place([0, 0]);
        let at = [left + x, top + y];
        self.draw
            .text_scaled(&name, at, rules::HEADING_COLOR, false, scale);
    }

    fn text_page(&mut self, key: &str) {
        let text = self.host.translate(key);
        let text = text.unwrap_or_else(|| english(key).to_owned());
        let mut style = TextStyle::default();
        style.font = Some(TEXT_FONT.to_owned());
        let text = Text::literal(text.trim_end_matches('\n')).with_style(style);
        let lines = self.host.text_split(&text, rules::TEXT_WIDTH);
        let [x, y] = self.place([0, 0]).map(|place| place as i32);
        let lines: Vec<GuiDraw> = (0..)
            .zip(lines.unwrap_or_default())
            .map(|(row, text)| GuiDraw::Text {
                text,
                x,
                y: y + row * rules::TEXT_LINE,
                color: rules::TEXT_COLOR,
                shadow: false,
            })
            .collect();
        if let Err(error) = self.draw.gui_paint(&lines) {
            log::error!("the text {key} was not drawn: {error:?}");
        }
    }

    fn crucible_page(&mut self, key: &str) {
        let book = recipe_types::client_book(self.host);
        let Some(recipe) = book.crucible_recipe_for(key) else {
            return;
        };
        self.heading(Kind::Crucible.title());
        self.overlay(crucible::PICTURE, crucible::PICTURE_AT);
        if let Some(stack) = recipe_stack(self.host, &recipe.output) {
            self.result(&stack, crucible::RESULT_AT);
        }
        self.line(&crucible::cost_line(recipe.vis), crucible::COST_AT);
        let aspects = recipe.aspects.sorted_by_name();
        for (at, (aspect, amount)) in crucible::aspects_at(aspects.len()).zip(aspects) {
            let icon = AspectIcon {
                amount,
                grey: true,
                ..AspectIcon::new(aspect)
            };
            let to = self.place(at);
            icon.draw(self.draw, to);
            if self.is_pointed(at) {
                self.aspect_tip(aspect);
            }
        }
    }

    fn arrows(&mut self, book: &Book, ticks: u64) {
        self.corner = [0, 0];
        for turn in Turn::BOTH.into_iter().filter(|turn| book.can_turn(*turn)) {
            let (scale, opacity) = Turn::look(turn.is_pointed(self.mouse), ticks);
            let [width, height] = Turn::SIZE;
            let [u, v] = turn.part();
            let to = swollen(self.place(turn.at()), Turn::SIZE, scale);
            let tint = ((opacity * 255.0).round() as u32) << 24 | 0xFF_FFFF;
            let part = picture([u, v, width, height]);
            self.draw.sprite(BOOK, part, to, Some(tint));
        }
    }

    fn show_tip(&mut self, mouse: [f32; 2]) {
        if self.tip.is_empty() {
            return;
        }
        if let Err(error) = self.draw.gui_tooltip(&self.tip, mouse) {
            log::error!("a tooltip of the Thaumonomicon was not drawn: {error:?}");
        }
    }
}

/// A recipe's stack as the engine's, of a `#tag` its first item; none when no mod has the item.
pub fn recipe_stack(
    host: &dyn ClientHost,
    stack: &rekkit_core::inventory::ItemStack,
) -> Option<ItemStack> {
    let stack = bridge::engine_stack(stack);
    game::build(named_item(host, &stack.item)?, &stack)
}

/// The rectangle at this place, scaled about its middle.
fn swollen(at: [f32; 2], size: [i32; 2], scale: f32) -> [f32; 4] {
    let size = size.map(|length| length as f32);
    let [x, y] = [0, 1].map(|axis| at[axis] + size[axis] * (1.0 - scale) / 2.0);
    [x, y, size[0] * scale, size[1] * scale]
}

/// The first line in aqua whatever it was, the others in grey unless they have a colour (`drawCustomTooltip`).
fn tip_lines(texts: impl IntoIterator<Item = Text>) -> Vec<Text> {
    let lines = texts.into_iter().enumerate().map(|(index, mut text)| {
        if index == 0 {
            text.style.color = Some("aqua".to_owned());
        } else if text.style.color.is_none() {
            text.style.color = Some("gray".to_owned());
        }
        text
    });
    lines.collect()
}

fn aspect_lines(aspect: Aspect) -> Vec<Text> {
    tip_lines([aspect.name(), aspect.meaning()].map(Text::literal))
}

/// A line of the engine's tooltip with the colour that comes beside it, red in the lowest byte; all bits set is none.
fn coloured(mut text: Text, color: u32) -> Text {
    if color != u32::MAX && text.style.color.is_none() {
        let [red, green, blue, _] = color.to_le_bytes();
        text.style.color = Some(format!("#{red:02x}{green:02x}{blue:02x}"));
    }
    text
}

fn click_hint() -> Text {
    let mut style = TextStyle::default();
    style.color = Some("dark_gray".to_owned());
    style.italic = Some(true);
    Text::literal(rules::CLICK_HINT).with_style(style)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::named_item::resolve;
    use serde_json::Value;
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use tc::recipes::book::{RecipeBook, TYPES};
    use tc::research::book::{recipe_ids, structures};

    fn data() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../content/data/thaumrust_3")
    }

    fn json(path: &Path) -> Value {
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    }

    /// Every recipe the mod ships, by its id.
    fn shipped_recipes(dir: &Path, id: &str, found: &mut HashMap<String, Value>) {
        for file in std::fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            let id = format!("{id}{}", path.file_stem().unwrap().to_str().unwrap());
            if path.is_dir() {
                shipped_recipes(&path, &format!("{id}/"), found);
            } else {
                found.insert(id, json(&path));
            }
        }
    }

    /// Vanilla's items and the mod's own.
    fn item(id: &str) -> Option<String> {
        let there = match id.split_once(':')? {
            ("minecraft", _) => true,
            ("thaumrust_3", name) => ["item", "block"]
                .map(|dir| data().join(format!("horizon/{dir}/{name}.json")))
                .iter()
                .any(|file| file.exists()),
            _ => false,
        };
        there.then(|| id.to_owned())
    }

    /// The first item of one of the mod's tags, in a game where another mod has every metal's nugget.
    fn first_of(tag: &str) -> Option<String> {
        let name = tag.strip_prefix("thaumrust_3:")?;
        let file = json(&data().join(format!("tags/item/{name}.json")));
        let first = file["values"][0]["id"].as_str()?;
        let metal = first.strip_prefix("#c:nuggets/")?;
        Some(format!("other:{metal}_nugget"))
    }

    #[test]
    fn every_page_of_the_book_has_a_result() {
        let mut recipes = HashMap::new();
        shipped_recipes(&data().join("recipe"), "thaumrust_3:", &mut recipes);
        let ours = recipes.iter().filter(|(_, recipe)| {
            let kind = recipe["type"].as_str();
            TYPES.iter().any(|known| kind == Some(known))
        });
        let (book, refused) = RecipeBook::load(ours.map(|(id, recipe)| (id.as_str(), recipe)));
        assert_eq!(refused, []);

        let mut metals = Vec::new();
        for (kind, key) in rules::pages().values().flatten().filter_map(Page::recipe) {
            let Some(ids) = recipe_ids(kind, key) else {
                assert!(structures().contains_key(key), "{key}");
                continue;
            };
            for id in ids {
                let name = recipes[*id]["result"]["id"].as_str().expect(id);
                let shown = resolve(name, item, first_of);
                let shown = shown.unwrap_or_else(|| panic!("{id} makes {name}"));
                if name.starts_with('#') {
                    // The game itself reads a crafting table's results, and knows no tags there.
                    assert_eq!(kind, Kind::Crucible, "{id}");
                    let output = &book.crucible_recipe_for(key).expect(key).output;
                    assert_eq!(output.item_id, name);
                    metals.push((shown, output.count));
                }
            }
        }
        metals.sort();
        let nuggets = ["lead", "silver", "tin"].map(|metal| (format!("other:{metal}_nugget"), 3));
        assert_eq!(metals, nuggets);
    }

    #[test]
    fn a_metal_no_mod_has_is_no_item() {
        let name = "#thaumrust_3:tin_nuggets";
        assert_eq!(resolve(name, |_| Some("an id"), |_| None), None);
    }

    #[test]
    fn an_arrow_swells_about_its_middle() {
        assert_eq!(swollen([10.0, 20.0], [12, 8], 1.5), [7.0, 18.0, 18.0, 12.0]);
        assert_eq!(swollen([10.0, 20.0], [12, 8], 1.0), [10.0, 20.0, 12.0, 8.0]);
    }

    #[test]
    fn a_tooltip_is_aqua_then_grey_and_keeps_a_colour_of_its_own() {
        let mut lines = tip_lines(["Ignis", "Fire"].map(Text::literal));
        lines.push(click_hint());
        let colors: Vec<_> = lines.iter().map(|l| l.style.color.as_deref()).collect();
        assert_eq!(colors, [Some("aqua"), Some("gray"), Some("dark_gray")]);
        let kept = tip_lines([Text::literal("a"), click_hint()]);
        assert_eq!(kept[1].style.color.as_deref(), Some("dark_gray"));
    }

    #[test]
    fn an_aspects_tooltip_is_its_name_over_its_meaning() {
        let wanted = [
            (Aspect::Fire.name(), "aqua"),
            (Aspect::Fire.meaning(), "gray"),
        ];
        let wanted = wanted.map(|(text, color)| {
            let mut style = TextStyle::default();
            style.color = Some(color.to_owned());
            Text::literal(text).with_style(style)
        });
        assert_eq!(aspect_lines(Aspect::Fire), wanted);
    }

    #[test]
    fn a_line_takes_the_colour_beside_it() {
        let color = |text: Text| text.style.color;
        let line = || Text::literal("a");
        assert_eq!(
            color(coloured(line(), 0xFF11_AA00)).as_deref(),
            Some("#00aa11")
        );
        assert_eq!(color(coloured(line(), u32::MAX)), None);
        let kept = color(coloured(click_hint(), 0xFF11_AA00));
        assert_eq!(kept.as_deref(), Some("dark_gray"));
    }

    #[test]
    fn the_pictures_have_two_pixels_to_a_unit() {
        assert_eq!(picture([0, 0, 256, 181]), [0.0, 0.0, 512.0, 362.0]);
        assert_eq!(picture(crucible::PICTURE), [0.0, 6.0, 112.0, 128.0]);
    }
}
