use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::holders;
use crate::items::{linking, notebook_menu};
use ex::client::link_fx;
use ex::client::textures::BOOK_COVER;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::page::Page;

mod link_lightning;

pub static DISARM: AtomicBool = AtomicBool::new(false);
static SOURCE: Mutex<Option<(u128, u32)>> = Mutex::new(None);
pub const MENU: &str = "mystcraft:book";
pub const NOTEBOOK: &str = "mystcraft:notebook";
const SIZE: [f32; 2] = [256.0, 180.0];
const HIDDEN: [f32; 2] = [-4000.0, -4000.0];
const PANEL: [f32; 4] = [150.0, 24.0, 92.0, 128.0];
const SKY: [f32; 3] = [0.36, 0.56, 0.86];
pub const COLS: usize = 9;
pub const ROWS: usize = 4;
static TICK: AtomicU32 = AtomicU32::new(0);
static PENDING: AtomicBool = AtomicBool::new(false);
static TO_SERVER: OnceLock<ToServer<Travel>> = OnceLock::new();
static WHEEL: AtomicI32 = AtomicI32::new(0);
static SCROLL_TO_SERVER: OnceLock<ToServer<Scroll>> = OnceLock::new();

#[derive(PayloadCodec)]
struct Travel {
    asked: bool,
}

#[derive(PayloadCodec)]
struct Scroll {
    rows: i32,
}

fn argb(c: [f32; 3]) -> u32 {
    let ch = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u32;
    0xFF00_0000 | (ch(c[0]) << 16) | (ch(c[1]) << 8) | ch(c[2])
}

fn tick() -> u32 {
    TICK.fetch_add(1, Ordering::Relaxed) / 2
}

pub fn screen() -> Screen {
    Screen {
        width: SIZE[0],
        height: SIZE[1],
        slots: vec![Some(HIDDEN)],
        inventory_x: HIDDEN[0],
        inventory_y: HIDDEN[1],
        own_labels: false,
        ..Screen::default()
    }
}

pub fn notebook_screen() -> Screen {
    let slots = (0..ROWS * COLS)
        .map(|i| {
            Some([
                8.0 + (i % COLS) as f32 * 18.0,
                18.0 + (i / COLS) as f32 * 18.0,
            ])
        })
        .collect();
    Screen {
        width: 176.0,
        height: 184.0,
        slots,
        inventory_x: 8.0,
        inventory_y: 102.0,
        own_labels: true,
        ..Screen::default()
    }
}

pub fn max_scroll(total: usize) -> usize {
    total.div_ceil(COLS).saturating_sub(ROWS)
}

pub fn visible(scroll: usize, total: usize) -> Range<usize> {
    let first = scroll.min(max_scroll(total)) * COLS;
    first..(first + ROWS * COLS).min(total)
}

pub fn draw(event: &mut MenuScreenDrawEvent<'_>) {
    let mut page = Page::new(event.draw, event.origin, BOOK_COVER, SIZE);
    let t = tick();
    let [top, bottom] = link_fx::panel_colours(SKY, t);
    let [x, y, w, h] = PANEL;
    let half = h / 2.0;
    page.fill([x, y, w, half], argb(top));
    page.fill([x, y + half, w, half], argb(bottom));
    page.fill([x, y + link_fx::band_y(t, h), w, 2.0], 0x40FF_FFFF);
    link_lightning::draw(&mut page, PANEL, DISARM.load(Ordering::Relaxed));
}

const UP: [f32; 4] = [120.0, 90.0, 12.0, 10.0];
const DOWN: [f32; 4] = [136.0, 90.0, 12.0, 10.0];

fn inside(rect: [f32; 4], mouse: [f32; 2], at: [f32; 4]) -> bool {
    let x = rect[0] + at[0];
    let y = rect[1] + at[1];
    mouse[0] >= x && mouse[0] < x + at[2] && mouse[1] >= y && mouse[1] < y + at[3]
}

pub fn panel_hit(rect: [f32; 4], mouse: [f32; 2]) -> bool {
    inside(rect, mouse, PANEL)
}

pub fn click(host: &dyn ClientHost, event: &ScreenMouseButtonPressedPreEvent<'_>) -> bool {
    if menu_open(host, NOTEBOOK) {
        let (rect, mouse) = (event.screen.rect, event.screen.mouse);
        let step = if inside(rect, mouse, UP) {
            -1
        } else if inside(rect, mouse, DOWN) {
            1
        } else {
            return false;
        };
        WHEEL.fetch_add(step, Ordering::Relaxed);
        return true;
    }
    let hit = menu_open(host, MENU) && panel_hit(event.screen.rect, event.screen.mouse);
    if hit {
        PENDING.store(true, Ordering::Relaxed);
    }
    hit
}

fn menu_open(host: &dyn ClientHost, wanted: &str) -> bool {
    host.screen_menu()
        .and_then(|menu| menu.kind(host))
        .flatten()
        .is_some_and(|id| id == wanted)
}

pub fn draw_arrows(event: &mut MenuScreenDrawEvent<'_>) {
    let mut page = Page::new(event.draw, event.origin, BOOK_COVER, [176.0, 184.0]);
    page.fill(UP, 0xFFD8_C8A0);
    page.fill(DOWN, 0xFFD8_C8A0);
}

pub fn wheel(host: &dyn ClientHost, dy: f64) -> bool {
    if !menu_open(host, NOTEBOOK) {
        return false;
    }
    let step = if dy > 0.0 {
        -1
    } else if dy < 0.0 {
        1
    } else {
        0
    };
    WHEEL.fetch_add(step, Ordering::Relaxed);
    true
}

pub fn client_tick(host: &mut dyn ClientHost) {
    if PENDING.swap(false, Ordering::Relaxed)
        && let Some(to_server) = TO_SERVER.get()
        && to_server.send(host, &Travel { asked: true }).is_err()
    {
        log::warn!(
            "mystcraft: book travel refused: the travel request could not be sent to the server"
        );
    }
    let rows = WHEEL.swap(0, Ordering::Relaxed);
    if rows != 0
        && let Some(to_server) = SCROLL_TO_SERVER.get()
    {
        let _ = to_server.send(host, &Scroll { rows });
    }
}

fn travel(host: &mut dyn ServerHost, player: u128) {
    if let Some(entity) = source_entity(player) {
        match crate::entities::linkbook_entity::opened_book(host, player, entity) {
            Some(book) => {
                linking::travel_from(host, player, &book);
            }
            None => {
                log::warn!(
                    "mystcraft: book travel refused: the book entity that player {player} opened is gone or out of reach"
                );
            }
        }
        return;
    }
    let held = Game::new(host)
        .map(|game| game.with_player(player, None))
        .and_then(|game| {
            let stack = game.main_hand()?;
            game.engine(&stack)
        });
    match (holders::opened_book(host, player), held) {
        (Some(book), _) => {
            linking::travel_from(host, player, &book);
        }
        (None, Some(held)) => {
            linking::travel_held(host, player, &held);
        }
        (None, None) => {
            log::warn!(
                "mystcraft: book travel refused: player {player} holds no linking book in the main hand and has no book open"
            );
        }
    }
}

pub fn from_entity(player: u128, entity: u32) {
    if let Ok(mut source) = SOURCE.lock() {
        *source = Some((player, entity));
    }
}

pub fn clear_source() {
    if let Ok(mut source) = SOURCE.lock() {
        *source = None;
    }
}

fn source_entity(player: u128) -> Option<u32> {
    let source = *SOURCE.lock().ok()?;
    source
        .filter(|(opened, _)| *opened == player)
        .map(|(_, entity)| entity)
}

pub fn open(host: &mut dyn ServerHost, player: u128, menu_id: &str, title: &str) -> Option<i32> {
    clear_source();
    let found = host.player(player)?;
    let Some(menu) = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == menu_id)
    else {
        log::warn!("mystcraft: the game has no menu {menu_id}");
        return None;
    };
    let opened = found.open_mod_menu(
        host,
        menu,
        Text::literal(title),
        Vec::new(),
        None,
        MenuReplace::CloseFirst,
    );
    match opened {
        Ok(Some(window)) => Some(window),
        Ok(None) => {
            log::warn!("mystcraft: the game did not open {menu_id}");
            None
        }
        Err(error) => {
            log::warn!("mystcraft: {menu_id} was refused: {error:?}");
            None
        }
    }
}

struct Book;

#[mod_api::horizon_part]
impl MenuPart for Book {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(screen())
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        draw(event);
    }
}

struct Notebook;

#[mod_api::horizon_part]
impl MenuPart for Notebook {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(notebook_screen())
    }

    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        notebook_menu::slot_rules(host, event);
    }

    fn menu_screen_draw(&self, _: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        draw_arrows(event);
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.menu_part(MENU, Book);
    r.menu_part(NOTEBOOK, Notebook);
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_server = version.play_to_server_typed::<Travel>(
        PayloadId("mystcraft:book_travel".to_owned()),
        |_, context| {
            let player = context.player().map_err(|error| format!("{error:?}"))?;
            let host = context
                .server_host()
                .map_err(|error| format!("{error:?}"))?;
            travel(host, player.uuid());
            Ok(())
        },
    );
    let _ = TO_SERVER.set(to_server);
    let scroll = version.play_to_server_typed::<Scroll>(
        PayloadId("mystcraft:notebook_scroll".to_owned()),
        |msg, context| {
            let player = context.player().map_err(|error| format!("{error:?}"))?;
            let host = context
                .server_host()
                .map_err(|error| format!("{error:?}"))?;
            let rows = isize::try_from(msg.rows).unwrap_or(0);
            notebook_menu::scroll(host, player.uuid(), rows);
            Ok(())
        },
    );
    let _ = SCROLL_TO_SERVER.set(scroll);
}
