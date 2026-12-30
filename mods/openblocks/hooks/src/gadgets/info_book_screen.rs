//! The info book's screen, a client's own: the server never hears of it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::MOD_ID;
use ox::gadgets::info_book::{DOCUMENTED, Documented, Kind};
use ox::gadgets::info_book_screen::{
    ARROW, CELL, Click, Font, GRID, LEAN, Line, PAGES, PAPER, PICTURE, Page, SIZE, TURN, TURNING,
    TURNING_SIZE, arrows, cell, click, ingredient, key, numbers, pages, pointed, runs, shown,
    turned, turned_picture,
};
use rekkit_hooks::page::LABEL;

const SHEET: &str = "openblocks:gui/book";
const IMAGE: &str = "openblocks:gui/bookimage";
/// The sheet's side.
const SHEET_SIZE: f32 = 256.0;
const PAGE_TURN: &str = "openblocks:pageturn";
/// The original's enchantments with a page of their own, in the book's order.
const ENCHANTMENTS: [&str; 3] = [
    "openblocks:explosive",
    "openblocks:last_stand",
    "openblocks:flim_flam",
];

/// What each cell of a recipe's grid takes.
type Grid = [Vec<ItemStack>; 9];

/// An open book.
struct Book {
    pages: Vec<Page>,
    index: usize,
    stacks: HashMap<&'static str, ItemStack>,
    grids: HashMap<&'static str, Grid>,
}

static OPENING: AtomicBool = AtomicBool::new(false);
static CLOSING: AtomicBool = AtomicBool::new(false);
static BOOK: Mutex<Option<Book>> = Mutex::new(None);

fn book() -> MutexGuard<'static, Option<Book>> {
    BOOK.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(_r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

/// The next tick opens it: a click may not open a screen by itself.
pub fn open() {
    OPENING.store(true, Relaxed);
}

pub fn client_tick_post(host: &mut dyn ClientHost) {
    if OPENING.swap(false, Relaxed) {
        *book() = Some(Book::new(host));
        host.mod_screen_open(MOD_ID);
    } else if host.mod_screen() != Some(MOD_ID) {
        *book() = None;
    }
}

/// The book on the screen.
fn shown_book(host: &dyn ClientHost) -> Option<MutexGuard<'static, Option<Book>>> {
    let open = host.mod_screen() == Some(MOD_ID);
    open.then(book).filter(|book| book.is_some())
}

pub fn screen_render_post(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let Some(mut open) = shown_book(host) else {
        return;
    };
    if let Some(open) = &mut *open {
        let screen = Screen {
            host,
            origin: origin(event.screen.rect),
            mouse: event.screen.mouse,
            ticks: host.clock().map_or(0, |clock| clock.game_time) as f64
                + f64::from(event.screen.partial_tick),
        };
        screen.draw(event.draw, open);
    }
}

/// A click in the book goes nowhere else.
pub fn screen_mouse_button_pressed_pre(
    host: &dyn ClientHost,
    event: &ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    let Some(mut open) = shown_book(host) else {
        return Flow::Continue;
    };
    let Some(open) = &mut *open else {
        return Flow::Continue;
    };
    let [x, y] = origin(event.screen.rect);
    let at = [event.screen.mouse[0] - x, event.screen.mouse[1] - y];
    match click(&open.pages, open.index, at) {
        Some(Click::Turn(to)) => open.turn(host, to),
        // The saves themselves are no folder a mod may open.
        Some(Click::Folder) => {
            host.open_folder(ClientFolder::Data);
        }
        Some(Click::Watch(url)) => {
            host.open_url(&url);
        }
        None => {}
    }
    Flow::Cancel
}

pub fn screen_key_pressed_pre(host: &dyn ClientHost, event: &ScreenKeyPressedPreEvent<'_>) -> Flow {
    let Some(mut open) = shown_book(host) else {
        return Flow::Continue;
    };
    let Some(open) = &mut *open else {
        return Flow::Continue;
    };
    if let Some(to) = key(event.key, open.index, open.pages.len()) {
        open.turn(host, to);
    } else if is_inventory_key(host, event.key) {
        // As in every screen with slots, the inventory's key closes it.
        CLOSING.store(true, Relaxed);
    } else {
        return Flow::Continue;
    }
    Flow::Cancel
}

fn is_inventory_key(host: &dyn ClientHost, key: &str) -> bool {
    let binds = host.all_keybinds();
    let inventory = binds.iter().find(|bind| bind.id == "key.inventory");
    inventory.is_some_and(|bind| bind.owner.is_empty() && bind.key == key)
}

/// A key may not close a screen by itself either.
pub fn close(host: &mut dyn ClientHost) {
    if CLOSING.swap(false, Relaxed) {
        host.mod_screen_close(MOD_ID);
    }
}

/// The book stands in the window's middle.
fn origin([x, y, w, h]: [f32; 4]) -> [f32; 2] {
    let [bw, bh] = SIZE;
    [x + ((w - bw) / 2.0).trunc(), y + ((h - bh) / 2.0).trunc()]
}

impl Book {
    fn new(host: &dyn ClientHost) -> Self {
        let has = |one: &Documented| {
            let item = host.item_key(&Identifier::parse(&one.id()).ok()?)?;
            Some((one.name, ItemStack::of(item)))
        };
        let stacks: HashMap<_, _> = DOCUMENTED.iter().filter_map(has).collect();
        let known = DOCUMENTED
            .iter()
            .filter(|one| stacks.contains_key(one.name));
        let name = |one: &Documented| host.translate(&one.title()).unwrap_or_default();
        let things: Vec<_> = known.map(|one| (*one, name(one))).collect();

        let known = host.enchantments();
        let enchanted = ENCHANTMENTS.map(|id| known.iter().any(|one| one.id == id));
        Self {
            pages: pages(&things, enchanted),
            index: 0,
            grids: grids(host, &things),
            stacks,
        }
    }

    fn turn(&mut self, host: &dyn ClientHost, to: usize) {
        let to = turned(to, self.pages.len());
        if to != self.index {
            self.index = to;
            host.play_local_sound(&SoundPlay::ui(PAGE_TURN), 0);
        }
    }
}

/// The first recipe of each thing, as the grid shows it.
fn grids(host: &dyn ClientHost, things: &[(Documented, String)]) -> HashMap<&'static str, Grid> {
    let recipes = host.recipes_of_type("minecraft:crafting");
    let of = |one: &Documented| {
        let id = one.id();
        let makes = |recipe: &&Recipe| {
            let made = recipe.results.first();
            made.is_some_and(|made| made.item().id(host).to_string() == id)
        };
        let recipe = recipes.iter().find(makes)?;
        Some((one.name, grid(host, recipe)?))
    };
    things.iter().filter_map(|(one, _)| of(one)).collect()
}

fn grid(host: &dyn ClientHost, recipe: &Recipe) -> Option<Grid> {
    let mut grid = Grid::default();
    let takes = |json: &serde_json::Value| -> Vec<ItemStack> {
        let read = host.recipe_ingredient(&json.to_string());
        let items = read.ok().flatten().map(|one| one.order);
        let item = |id: &String| host.item_key(&Identifier::parse(id).ok()?);
        let items = items.unwrap_or_default();
        items.iter().filter_map(item).map(ItemStack::of).collect()
    };
    if let Some(rows) = recipe.json.get("pattern").and_then(|rows| rows.as_array()) {
        let keys = recipe.json.get("key")?;
        for (y, row) in rows.iter().enumerate() {
            for (x, letter) in row.as_str()?.chars().enumerate() {
                if let Some(taken) = keys.get(letter.to_string()) {
                    *grid.get_mut(y * 3 + x)? = takes(taken);
                }
            }
        }
    } else {
        let all = recipe.json.get("ingredients")?.as_array()?;
        for (cell, taken) in grid.iter_mut().zip(all) {
            *cell = takes(taken);
        }
    }
    Some(grid)
}

/// One drawing of the book.
struct Screen<'a> {
    host: &'a dyn ClientHost,
    origin: [f32; 2],
    mouse: [f32; 2],
    ticks: f64,
}

impl Screen<'_> {
    fn draw(&self, draw: &mut dyn DrawContext, book: &Book) {
        let [w, h] = draw.size();
        draw.fill_gradient([0.0, 0.0, w, h], 0xC010_1010, 0xD010_1010);
        self.paper(draw);
        let [ox, oy] = self.origin;
        let mouse = [self.mouse[0] - ox, self.mouse[1] - oy];
        for (arrow, _) in arrows(book.index, book.pages.len()) {
            self.part(draw, arrow.at, arrow.under(mouse));
        }
        let say = |key: &str| self.host.translate(key).unwrap_or_default();
        let lines = {
            let width = |text: &str| draw.text_width(text);
            let font = Font {
                say: &say,
                width: &width,
            };
            let numbers = numbers(book.index, book.pages.len(), &font);
            let mut lines = vec![([0.0; 2], numbers.to_vec())];
            for (page, at) in book.pages.iter().skip(book.index).zip(PAGES) {
                lines.push((at, page.lines(&font)));
            }
            lines
        };
        for (page, at) in book.pages.iter().skip(book.index).zip(PAGES) {
            self.page(draw, book, page, at);
        }
        for (at, lines) in lines {
            for line in lines {
                self.write(draw, &line, at);
            }
        }
        // A tooltip lies over both pages.
        for (page, [x, y]) in book.pages.iter().skip(book.index).zip(PAGES) {
            if let Some(name) = self.tooltip(book, page, [mouse[0] - x, mouse[1] - y])
                && let Err(error) = draw.gui_tooltip(&[Text::literal(&name)], self.mouse)
            {
                log::error!("the info book's tooltip {name}: {error:?}");
            }
        }
    }

    /// The left page is the right one's picture, mirrored.
    fn paper(&self, draw: &mut dyn DrawContext) {
        let [_, _, w, h] = PAPER;
        let [x, y] = self.origin;
        let corners = [[x, y], [x, y + h], [x + w, y + h], [x + w, y]];
        let (u, v) = (w / SHEET_SIZE, h / SHEET_SIZE);
        let uv = [[u, 0.0], [u, v], [0.0, v], [0.0, 0.0]];
        draw.sprite_quad(SHEET, corners, uv, None);
        self.part(draw, [w, 0.0], PAPER);
    }

    fn part(&self, draw: &mut dyn DrawContext, at: [f32; 2], from: [f32; 4]) {
        let [x, y] = self.at(at);
        draw.sprite(SHEET, from, [x, y, from[2], from[3]], None);
    }

    fn at(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        [self.origin[0] + x, self.origin[1] + y]
    }

    fn page(&self, draw: &mut dyn DrawContext, book: &Book, page: &Page, at: [f32; 2]) {
        let within = |[x, y]: [f32; 2]| [at[0] + x, at[1] + y];
        if let Some((part, _)) = page.button() {
            self.part(draw, within(part.at), part.from);
        }
        match page {
            Page::Picture => {
                let [px, py, w, h] = PICTURE;
                let [left, top] = self.at(within([px, py]));
                let from = [0.0, 0.0, w, h];
                draw.sprite(IMAGE, from, [left, top, w, h], None);
            }
            Page::Things(some) => {
                for (n, (one, _)) in some.iter().enumerate() {
                    if let Some(stack) = book.stacks.get(one.name) {
                        draw.item_stack(stack, self.at(within(cell(n))), CELL);
                    }
                }
            }
            Page::Thing(one) => {
                self.part(draw, within(ARROW.at), ARROW.from);
                if let Some(grid) = book.grids.get(one.name) {
                    self.part(draw, within(GRID.at), GRID.from);
                    for (n, taken) in grid.iter().enumerate() {
                        if let Some(stack) = taken.get(self.turn_of(n, taken)) {
                            draw.item_stack(stack, self.at(within(ingredient(n))), 16.0);
                        }
                    }
                }
                if let Some(stack) = book.stacks.get(one.name) {
                    self.turning(draw, *one, stack, self.at(within(TURNING)));
                }
            }
            _ => {}
        }
    }

    /// Which of the items a cell takes it shows now.
    fn turn_of(&self, n: usize, taken: &[ItemStack]) -> usize {
        shown(self.ticks as i64, n, taken.len())
    }

    fn turning(
        &self,
        draw: &mut dyn DrawContext,
        one: Documented,
        stack: &ItemStack,
        at: [f32; 2],
    ) {
        let angle = (self.ticks * f64::from(TURN) % 360.0) as f32;
        let [x, y] = at;
        let drawn = match one.kind {
            Kind::Block => self.block(draw, one, at, angle).is_some(),
            Kind::Item => {
                let sprite = one.sprite();
                let uv = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
                turned_picture(angle).all(|corners| {
                    let corners = corners.map(|[dx, dy]| [x + dx, y + dy]);
                    draw.sprite_quad(&sprite, corners, uv, None)
                })
            }
        };
        if !drawn {
            let half = TURNING_SIZE / 2.0;
            draw.item_stack(stack, [x - half, y - half], TURNING_SIZE);
        }
    }

    fn block(
        &self,
        draw: &mut dyn DrawContext,
        one: Documented,
        [x, y]: [f32; 2],
        angle: f32,
    ) -> Option<()> {
        let block = self.host.block_key(&one.id())?;
        let state = BlockState::of(&self.host.block_states(), block, &[]).ok()?;
        // Room for a cube seen from its edge, from corner to corner.
        let rect = [x - 30.0, y - 30.0, x + 30.0, y + 30.0];
        let view = SceneView::new([0.5; 3], angle, LEAN, TURNING_SIZE);
        let scene = Scene::new(vec![SceneBlock::new([0; 3], state, None)]);
        draw.draw_scene(rect, &scene, view).ok()
    }

    fn tooltip(&self, book: &Book, page: &Page, mouse: [f32; 2]) -> Option<String> {
        let stack = match page {
            Page::Things(some) => {
                let over = |[x, y]: [f32; 2]| {
                    (x..x + CELL).contains(&mouse[0]) && (y..y + CELL).contains(&mouse[1])
                };
                let (_, (one, _)) = some.iter().enumerate().find(|(n, _)| over(cell(*n)))?;
                book.stacks.get(one.name)?
            }
            Page::Thing(one) => {
                let n = pointed(mouse)?;
                let taken = &book.grids.get(one.name)?[n];
                taken.get(self.turn_of(n, taken))?
            }
            _ => return None,
        };
        Some(self.host.hover_name(stack))
    }

    /// A line in the originals' grey; its bold parts are written twice, one pixel apart.
    fn write(&self, draw: &mut dyn DrawContext, line: &Line, page: [f32; 2]) {
        let [mut x, y] = self.at([page[0] + line.at[0], page[1] + line.at[1]]);
        let mut bold = false;
        for (code, part) in runs(&line.text) {
            bold = match code {
                Some('l') => true,
                Some('r') => false,
                _ => bold,
            };
            let part = if bold {
                format!("§l{part}")
            } else {
                part.to_owned()
            };
            let wide = draw.text_width(&part);
            draw.text_scaled(&part, [x, y], 0xFF00_0000 | LABEL, false, line.scale);
            x += wide * line.scale;
        }
    }
}
