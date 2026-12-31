use std::sync::atomic::{AtomicUsize, Ordering};

use mod_api::*;

const SIZE: [f32; 2] = [256.0, 180.0];
const HIDDEN: [f32; 2] = [-4000.0, -4000.0];
const PREV: [f32; 4] = [14.0, 156.0, 40.0, 20.0];
const NEXT: [f32; 4] = [202.0, 156.0, 40.0, 20.0];
const PARCHMENT: u32 = 0xFFE9_D9B0;
const INK: u32 = 0xFF3B_2A14;
const WRAP: usize = 38;
const LINE: f32 = 10.0;
const LINES: usize = 12;
static PAGE: AtomicUsize = AtomicUsize::new(0);

pub struct Book {
    pub item: &'static str,
    pub menu: &'static str,
    pub topic: &'static str,
    pub pages: usize,
}

pub const BOOKS: [Book; 4] = [
    Book {
        item: "tconstruct:manual_book",
        menu: "tconstruct:manual_book_screen",
        topic: "manual",
        pages: 7,
    },
    Book {
        item: "tconstruct:smeltery_book",
        menu: "tconstruct:smeltery_book_screen",
        topic: "smeltery",
        pages: 6,
    },
    Book {
        item: "tconstruct:materials_book",
        menu: "tconstruct:materials_book_screen",
        topic: "materials",
        pages: 6,
    },
    Book {
        item: "tconstruct:weaponry_book",
        menu: "tconstruct:weaponry_book_screen",
        topic: "weaponry",
        pages: 4,
    },
];

fn screen() -> Screen {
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

fn wrap(text: &str) -> Vec<String> {
    text.split_whitespace()
        .fold(Vec::<String>::new(), |mut lines, word| {
            match lines.last_mut() {
                Some(line) if line.len() + 1 + word.len() <= WRAP => {
                    line.push(' ');
                    line.push_str(word);
                }
                _ => lines.push(word.to_owned()),
            }
            lines
        })
}

fn inside(rect: [f32; 4], mouse: [f32; 2], at: [f32; 4]) -> bool {
    let x = rect[0] + at[0];
    let y = rect[1] + at[1];
    mouse[0] >= x && mouse[0] < x + at[2] && mouse[1] >= y && mouse[1] < y + at[3]
}

fn draw(host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>, book: &Book) {
    let o = event.origin;
    let at = |r: [f32; 4]| [o[0] + r[0], o[1] + r[1], r[2], r[3]];
    let draw = &mut *event.draw;
    draw.fill([o[0], o[1], SIZE[0], SIZE[1]], PARCHMENT);
    let title = host
        .translate(&format!("item.{}", book.item.replace(':', ".")))
        .unwrap_or_default();
    draw.text(&title, [o[0] + 12.0, o[1] + 12.0], INK, false);
    if book.pages == 0 {
        return;
    }
    let page = PAGE.load(Ordering::Relaxed).min(book.pages - 1);
    let key = format!("book.tconstruct.{}.page{}", book.topic, page + 1);
    let text = host.translate(&key).unwrap_or(key);
    for (i, line) in wrap(&text).iter().take(LINES).enumerate() {
        draw.text(
            line,
            [o[0] + 12.0, o[1] + 36.0 + i as f32 * LINE],
            INK,
            false,
        );
    }
    let number = format!("{} / {}", page + 1, book.pages);
    draw.text(&number, [o[0] + 110.0, o[1] + 162.0], INK, false);
    if book.pages > 1 {
        let _ = draw.widget_button(at(PREV), &Text::literal("<"), true, false);
        let _ = draw.widget_button(at(NEXT), &Text::literal(">"), true, false);
    }
}

pub fn click(host: &dyn ClientHost, event: &ScreenMouseButtonPressedPreEvent<'_>) -> bool {
    let Some(book) = host
        .screen_menu()
        .and_then(|menu| menu.kind(host))
        .flatten()
        .and_then(|menu| BOOKS.iter().find(|book| menu == book.menu))
    else {
        return false;
    };
    let (rect, mouse) = (event.screen.rect, event.screen.mouse);
    let page = PAGE.load(Ordering::Relaxed);
    if inside(rect, mouse, PREV) {
        PAGE.store(page.saturating_sub(1), Ordering::Relaxed);
    } else if inside(rect, mouse, NEXT) {
        PAGE.store(
            (page + 1).min(book.pages.saturating_sub(1)),
            Ordering::Relaxed,
        );
    } else {
        return false;
    }
    true
}

fn open(host: &mut dyn ServerHost, player: u128, book: &Book) -> Option<i32> {
    let found = host.player(player)?;
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|key| key.id(host) == book.menu)?;
    let title = Text::translate(format!("item.{}", book.item.replace(':', ".")), Vec::new());
    found
        .open_mod_menu(host, menu, title, Vec::new(), None, MenuReplace::CloseFirst)
        .ok()
        .flatten()
}

struct Shelf(usize);

#[mod_api::horizon_part]
impl MenuPart for Shelf {
    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        PAGE.store(0, Ordering::Relaxed);
        Some(screen())
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        draw(host, event, &BOOKS[self.0]);
    }
}

struct Use(usize);

#[mod_api::horizon_part]
impl ItemPart for Use {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if !matches!(event.hand, Hand::Main) {
            return None;
        }
        open(host, event.player, &BOOKS[self.0]).map(|_| InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for (index, book) in BOOKS.iter().enumerate() {
        r.menu_part(book.menu, Shelf(index));
        let item = r.item_key(book.item);
        r.item_part(item, Use(index));
    }
}
