//! The info book's screen: its pages in order (`GuiInfoBook.createRoot`), what stands on each, and
//! what a click on it does. Places are in GUI pixels from the top left of the open book, or of a page.

use super::info_book::{Documented, Kind};

/// The open book, two pages wide.
pub const SIZE: [f32; 2] = [422.0, 180.0];
/// Where the left page's and the right page's contents begin.
pub const PAGES: [[f32; 2]; 2] = [[20.0, 15.0], [221.0, 15.0]];
/// The room a page's contents keep to.
const PAGE: [f32; 2] = [180.0, 140.0];
/// The parts of the book's sheet, `[x, y, w, h]`: one page (the left one is it, mirrored), the
/// recipe's grid and arrow, and the buttons' pictures.
pub const PAPER: [f32; 4] = [0.0, 0.0, 211.0, 180.0];
pub const GRID: Part = Part::new([10.0, 20.0], [0.0, 180.0, 56.0, 56.0]);
pub const ARROW: Part = Part::new([75.0, 40.0], [60.0, 198.0, 48.0, 15.0]);
const WATCH: [f32; 4] = [0.0, 236.0, 12.0, 8.0];
const FOLDER: [f32; 4] = [12.0, 236.0, 12.0, 8.0];
/// The middle of the thing that a recipe makes, which turns there, and its size.
pub const TURNING: [f32; 2] = [155.0, 45.0];
pub const TURNING_SIZE: f32 = 30.0;
/// How far it turns in a tick: 0.6 degrees a frame in the original, at sixty frames a second.
pub const TURN: f32 = 1.8;
/// How far its top leans towards the reader, in degrees.
pub const LEAN: f32 = 20.0;
/// The ticks for which a cell of the grid shows one of the items it takes.
pub const SHOWN: i64 = 21;
/// The picture on the first page.
pub const PICTURE: [f32; 4] = [42.0, 35.0, 95.0, 70.0];
/// The height of a line of the font.
const LINE: f32 = 9.0;

/// A part of the sheet and its place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub at: [f32; 2],
    pub from: [f32; 4],
}

impl Part {
    const fn new(at: [f32; 2], from: [f32; 4]) -> Self {
        Self { at, from }
    }

    /// The part to draw while the mouse is over it, for the two arrows.
    pub fn under(self, mouse: [f32; 2]) -> [f32; 4] {
        let [x, y, w, h] = self.from;
        let x = if inside(self.place(), mouse) {
            x + 23.0
        } else {
            x
        };
        [x, y, w, h]
    }

    fn place(self) -> [f32; 4] {
        [self.at[0], self.at[1], self.from[2], self.from[3]]
    }
}

const BACK: Part = Part::new([24.0, 158.0], [57.0, 226.0, 18.0, 10.0]);
const ON: Part = Part::new([380.0, 158.0], [57.0, 213.0, 18.0, 10.0]);
/// Where the left and the right page say their number.
const NUMBERS: [[f32; 2]; 2] = [[85.0, 163.0], [295.0, 163.0]];

fn inside([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && px < x + w && py >= y && py < y + h
}

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Blank,
    Picture,
    /// A title over a text.
    Text {
        title: &'static str,
        text: &'static str,
        folder: bool,
    },
    /// The welcome, and the sections with their pages.
    Contents(Vec<(&'static str, usize)>),
    Section(&'static str),
    /// Sixteen things at most, each with its page.
    Things(Vec<(Documented, usize)>),
    /// What a block or item is and how it is made.
    Thing(Documented),
}

/// What a click does.
#[derive(Clone, Debug, PartialEq)]
pub enum Click {
    Turn(usize),
    /// Open the folder of the saved inventories.
    Folder,
    /// Show its video.
    Watch(Documented),
}

/// A line of text with its place and scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub at: [f32; 2],
    pub scale: f32,
}

/// The language and the font: a key's text, and a text's width.
pub struct Font<'a> {
    pub say: &'a dyn Fn(&str) -> String,
    pub width: &'a dyn Fn(&str) -> f32,
}

/// The whole book. `things` are the blocks and items this game has, with the names they are sorted
/// by, and `enchanted` says which of unstable, last stand and flim flam it has.
pub fn pages(things: &[(Documented, String)], enchanted: [bool; 3]) -> Vec<Page> {
    let mut book = vec![
        Page::Blank,
        Page::Picture,
        text(
            "openblocks.gui.credits.title",
            "openblocks.gui.credits.content",
        ),
    ];
    let contents = book.len();
    book.push(Page::Blank);

    let mut sections = Vec::new();
    let mut section = |book: &mut Vec<Page>, title| {
        align(book);
        sections.push((title, book.len()));
        book.extend([Page::Blank, Page::Section(title)]);
    };
    for (title, kind) in [
        ("openblocks.gui.blocks", Kind::Block),
        ("openblocks.gui.items", Kind::Item),
    ] {
        section(&mut book, title);
        let mut of: Vec<_> = things.iter().filter(|(one, _)| one.kind == kind).collect();
        of.sort_by_key(|(one, name)| format!("{name}:{}", one.id()));
        let lists = of.len().div_ceil(CELLS);
        let first = (book.len() + lists).next_multiple_of(2);
        let paged: Vec<_> = of.iter().map(|(one, _)| *one).zip(first..).collect();
        book.extend(paged.chunks(CELLS).map(|some| Page::Things(some.to_vec())));
        align(&mut book);
        book.extend(paged.into_iter().map(|(one, _)| Page::Thing(one)));
    }

    section(&mut book, "openblocks.gui.misc");
    book.extend([
        text(
            "openblocks.gui.config.title",
            "openblocks.gui.config.content",
        ),
        Page::Text {
            title: "openblocks.gui.restore_inv.title",
            text: "openblocks.gui.restore_inv.content",
            folder: true,
        },
        text("openblocks.gui.bkey.title", "openblocks.gui.bkey.content"),
    ]);
    let enchantments = [
        text(
            "openblocks.gui.unstable.title",
            "openblocks.gui.unstable.content",
        ),
        text(
            "openblocks.gui.laststand.title",
            "openblocks.gui.laststand.content",
        ),
        text(
            "openblocks.gui.flimflam.title",
            "openblocks.gui.flimflam.content",
        ),
    ];
    let known = enchantments.into_iter().zip(enchanted);
    book.extend(known.filter(|(_, has)| *has).map(|(page, _)| page));
    book[contents] = Page::Contents(sections);
    book
}

fn text(title: &'static str, text: &'static str) -> Page {
    Page::Text {
        title,
        text,
        folder: false,
    }
}

/// A section, and a thing's first page, begin on the left.
fn align(book: &mut Vec<Page>) {
    if !book.len().is_multiple_of(2) {
        book.push(Page::Blank);
    }
}

/// The pages after `to` in a book of `pages` are open: always a left one, and never none.
pub fn turned(to: usize, pages: usize) -> usize {
    to.min(pages.saturating_sub(1)) & !1
}

/// The two arrows of a book of `pages` that is open at `index`, with the page each turns to.
pub fn arrows(index: usize, pages: usize) -> impl Iterator<Item = (Part, usize)> {
    let back = (index > 0).then(|| (BACK, index.saturating_sub(2)));
    let on = (index + 2 < pages).then_some((ON, index + 2));
    back.into_iter().chain(on)
}

/// The page a key turns to.
pub fn key(key: &str, index: usize, pages: usize) -> Option<usize> {
    let to = match key {
        "key.keyboard.home" => 0,
        "key.keyboard.end" => pages,
        "key.keyboard.page.up" => index.saturating_sub(2),
        "key.keyboard.page.down" if index + 2 < pages => index + 2,
        _ => return None,
    };
    Some(turned(to, pages))
}

/// What a click at `at` in the book does when it is open at `index`.
pub fn click(book: &[Page], index: usize, at: [f32; 2]) -> Option<Click> {
    for (arrow, to) in arrows(index, book.len()) {
        if inside(arrow.place(), at) {
            return Some(Click::Turn(to));
        }
    }
    let open = book.iter().skip(index).zip(PAGES);
    open.flat_map(|(page, [x, y])| {
        let mouse = [at[0] - x, at[1] - y];
        page.buttons()
            .into_iter()
            .filter(move |(place, _)| inside(*place, mouse))
    })
    .map(|(_, does)| does)
    .next()
}

/// The numbers of the two open pages; `say` has two places for a number.
pub fn numbers(index: usize, pages: usize, font: &Font) -> [Line; 2] {
    let all = pages.next_multiple_of(2);
    let says = (font.say)("openblocks.misc.page");
    [1, 2].map(|side| Line {
        text: fill(&says, [index + side, all]),
        at: NUMBERS[side - 1],
        scale: 0.5,
    })
}

/// Puts the numbers where the text has `%d` or `%s`.
fn fill(text: &str, numbers: [usize; 2]) -> String {
    numbers.iter().fold(text.replace("%d", "%s"), |text, n| {
        text.replacen("%s", &n.to_string(), 1)
    })
}

/// The things on a list stand four by four, half again as large as in a slot.
const CELLS: usize = 16;
pub const CELL: f32 = 24.0;

/// Where the `n`th thing of a list stands.
pub fn cell(n: usize) -> [f32; 2] {
    let step = |over: f32| CELL + ((over - 4.0 * CELL) / 3.0).floor();
    let place = |n: usize, over| n as f32 * step(over);
    [place(n % 4, PAGE[0]), place(n / 4, PAGE[1])]
}

/// Where the `n`th item of the recipe's grid stands, and the square in which it is under the mouse.
pub fn ingredient(n: usize) -> [f32; 2] {
    let place = |from: f32, n: usize| from + 1.0 + n as f32 * 19.0;
    [place(GRID.at[0], n % 3), place(GRID.at[1], n / 3)]
}

/// Which of the grid's cells, of the nine, is under the mouse.
pub fn pointed(mouse: [f32; 2]) -> Option<usize> {
    let within = |[x, y]: [f32; 2]| inside([x - 1.0, y - 1.0, 18.0, 18.0], mouse);
    (0..9).find(|n| within(ingredient(*n)))
}

/// Which of the `kinds` items that cell `n` takes it shows at this time.
pub fn shown(time: i64, n: usize, kinds: usize) -> usize {
    let turn = time.div_euclid(SHOWN) as u64;
    // Neighbours that take the same things do not all show the same one.
    let mixed = (turn ^ ((n as u64) << 32)).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 33;
    mixed as usize % kinds.max(1)
}

impl Page {
    /// The places a click does something at.
    pub fn buttons(&self) -> Vec<([f32; 4], Click)> {
        match self {
            Page::Text { folder: true, .. } => vec![(BUTTON, Click::Folder)],
            Page::Contents(sections) => {
                let place = |n| [MARGIN, entry(n), BUDGET, LINE];
                let sections = sections.iter().enumerate();
                sections
                    .map(|(n, &(_, page))| (place(n), Click::Turn(page)))
                    .collect()
            }
            Page::Things(some) => {
                let place = |n| {
                    let [x, y] = cell(n);
                    [x, y, CELL, CELL]
                };
                let some = some.iter().enumerate();
                some.map(|(n, &(_, page))| (place(n), Click::Turn(page)))
                    .collect()
            }
            Page::Thing(one) if one.video.is_some() => vec![(BUTTON, Click::Watch(*one))],
            _ => Vec::new(),
        }
    }

    /// The picture of its button, if it has one, with the button's words.
    pub fn button(&self) -> Option<(Part, &'static str)> {
        let (from, key) = match self {
            Page::Text { folder: true, .. } => (FOLDER, "openblocks.gui.save_folder"),
            Page::Thing(one) if one.video.is_some() => (WATCH, "openblocks.gui.watch_video"),
            _ => return None,
        };
        Some((Part::new([BUTTON[0], BUTTON[1]], from), key))
    }

    /// Everything written on the page.
    pub fn lines(&self, font: &Font) -> Vec<Line> {
        let mut lines = match self {
            Page::Blank | Page::Picture | Page::Things(_) => Vec::new(),
            Page::Text { title, text, .. } => titled(title, text, font),
            Page::Contents(sections) => {
                let mut lines = titled(
                    "openblocks.gui.welcome.title",
                    "openblocks.gui.welcome.content",
                    font,
                );
                for (n, (title, page)) in sections.iter().enumerate() {
                    lines.extend(contents(n, title, page + 2, font));
                }
                lines
            }
            Page::Section(title) => {
                let block = Block {
                    at: [None, None],
                    size: [PAGE[0], 40.0],
                    scale: 2.0,
                    gap: 0.0,
                };
                let mut lines = block.lines(&(font.say)(title), font);
                // Its height is taken for that of the text before it is scaled.
                let top = ((PAGE[1] - LINE * lines.len() as f32) / 2.0).trunc();
                lines.iter_mut().for_each(|line| line.at[1] += top);
                lines
            }
            Page::Thing(one) => {
                let mut lines = vec![middle(&(font.say)(&one.title()), 2.0, font)];
                let block = Block {
                    at: [Some(10.0), Some(80.0)],
                    size: [PAGE[0] - 5.0, 200.0],
                    scale: 0.5,
                    gap: 4.0,
                };
                lines.extend(block.lines(&(font.say)(&one.description()), font));
                lines
            }
        };
        if let Some((part, key)) = self.button() {
            lines.push(Line {
                text: (font.say)(key),
                at: [part.at[0] + 15.0, part.at[1] + 2.0],
                scale: 0.5,
            });
        }
        lines
    }
}

const BUTTON: [f32; 4] = [10.0, 133.0, 50.0, 8.0];

/// The contents' lines: from here, this wide, and one below the other.
const MARGIN: f32 = 20.0;
const BUDGET: f32 = 140.0;

fn entry(n: usize) -> f32 {
    70.0 + n as f32 * 15.0
}

/// A section's name, dots, and the page it begins on.
fn contents(n: usize, title: &str, page: usize, font: &Font) -> [Line; 2] {
    let title = (font.say)(title);
    let page = page.to_string();
    let wide = |text: &str| (font.width)(text);
    let used = wide(&title) + wide(&page) + 2.0 * wide(" ");
    let (left, dot) = (BUDGET - used, wide("."));
    let mut dots = 0;
    while dot > 0.0 && left - (dots + 1) as f32 * dot > 0.0 {
        dots += 1;
    }
    let after = MARGIN + wide(&title) + left - dots as f32 * dot;
    let line = |text, x| Line {
        text,
        at: [x, entry(n)],
        scale: 1.0,
    };
    [
        line(title, MARGIN),
        line(format!("{} {page}", ".".repeat(dots)), after),
    ]
}

/// A line in the middle of the page.
fn middle(text: &str, y: f32, font: &Font) -> Line {
    Line {
        text: text.to_owned(),
        at: [((PAGE[0] - (font.width)(text)) / 2.0).trunc(), y],
        scale: 1.0,
    }
}

fn titled(title: &str, text: &str, font: &Font) -> Vec<Line> {
    let block = Block {
        at: [None, Some(35.0)],
        size: [PAGE[0] - 20.0, 300.0],
        scale: 0.5,
        gap: 2.0,
    };
    let mut lines = vec![middle(&(font.say)(title), 12.0, font)];
    lines.extend(block.lines(&(font.say)(text), font));
    lines
}

/// A text that wraps in its box (`GuiComponentLabel`). Without an x it stands in the page's middle.
struct Block {
    at: [Option<f32>; 2],
    size: [f32; 2],
    scale: f32,
    gap: f32,
}

impl Block {
    fn lines(&self, text: &str, font: &Font) -> Vec<Line> {
        let most = (self.size[1] / self.scale / (LINE + self.gap)).floor() as usize;
        let text = text.replace("\\n", "\n");
        let mut lines = wrap(&text, (self.size[0] / self.scale).floor(), font.width);
        let widest = lines.iter().map(|line| measure(line, font.width));
        // `GuiComponentLabel#getWidth`: a large text counts as no wider than it may be unscaled.
        let most_wide = (self.size[0] / self.scale).floor();
        let widest = (widest.fold(0.0, f32::max) * self.scale).floor();
        let widest = widest.min(most_wide);
        let [x, y] = self.at;
        let x = x.unwrap_or(((PAGE[0] - widest) / 2.0).trunc());
        let y = y.unwrap_or_default();
        lines.truncate(most);
        let down = (LINE + self.gap) * self.scale;
        let lines = lines.into_iter().enumerate();
        lines
            .map(|(n, text)| Line {
                text,
                at: [x, y + n as f32 * down],
                scale: self.scale,
            })
            .collect()
    }
}

/// The lines of a text, broken as the original's font does (`listFormattedStringToWidth`). The
/// style codes that hold at a break hold on after it.
fn wrap(text: &str, most: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut rest = text.to_owned();
    while !rest.is_empty() {
        let (line, after) = rest.split_at(fitting(&rest, most, width));
        let next = after.strip_prefix([' ', '\n']).unwrap_or(after);
        let next = if after.is_empty() {
            String::new()
        } else {
            held(line) + next
        };
        lines.push(line.to_owned());
        rest = next;
    }
    lines
}

/// Where the first line of `text` ends: at a line end, else at the last space before it is wider
/// than `most`, else at the letter that is too much. One letter always fits.
fn fitting(text: &str, most: f32, width: &dyn Fn(&str) -> f32) -> usize {
    let (mut wide, mut bold) = (0.0, false);
    let (mut space, mut begun) = (None, false);
    let mut letters = text.char_indices();
    while let Some((at, letter)) = letters.next() {
        match letter {
            '\n' => return at,
            '§' => {
                bold = bolder(
                    bold,
                    letters.next().map(|(_, code)| code.to_ascii_lowercase()),
                );
                continue;
            }
            ' ' => space = Some(at),
            _ => {}
        }
        wide += width(letter.encode_utf8(&mut [0; 4])) + f32::from(u8::from(bold));
        if wide > most && begun {
            return space.unwrap_or(at);
        }
        begun = true;
    }
    text.len()
}

/// Whether letters are bold after a style code; a colour ends it too.
fn bolder(bold: bool, code: Option<char>) -> bool {
    match code {
        Some('l') => true,
        Some('0'..='9' | 'a'..='f' | 'r') => false,
        _ => bold,
    }
}

/// The style codes of a text, small, each with what is written in it.
pub fn runs(text: &str) -> impl Iterator<Item = (Option<char>, &str)> {
    text.split('§').enumerate().map(|(n, part)| {
        let mut letters = part.chars();
        match (n, letters.next()) {
            (0, _) | (_, None) => (None, part),
            (_, Some(code)) => (Some(code.to_ascii_lowercase()), letters.as_str()),
        }
    })
}

/// How wide a text is drawn: bold letters are one wider, codes nothing.
pub fn measure(text: &str, width: &dyn Fn(&str) -> f32) -> f32 {
    let mut bold = false;
    let mut wide = 0.0;
    for (code, part) in runs(text) {
        bold = bolder(bold, code);
        let more = if bold { part.chars().count() } else { 0 };
        wide += width(part) + more as f32;
    }
    wide
}

/// The codes still in force at the end of `text`.
fn held(text: &str) -> String {
    let mut held = String::new();
    for (code, _) in runs(text) {
        match code {
            Some('r') => held.clear(),
            Some(code) => {
                if code.is_ascii_hexdigit() {
                    held.clear();
                }
                held.extend(['§', code]);
            }
            None => {}
        }
    }
    held
}

#[cfg(test)]
mod tests {
    use super::super::info_book::DOCUMENTED;
    use super::*;

    /// Six to a letter, two to a dot and four to a space.
    fn width(text: &str) -> f32 {
        let wide = |c| match c {
            '.' => 2.0,
            ' ' => 4.0,
            _ => 6.0,
        };
        text.chars().map(wide).sum()
    }

    fn all() -> Vec<(Documented, String)> {
        let name = |one: Documented| (one, one.name.to_owned());
        DOCUMENTED.into_iter().map(name).collect()
    }

    fn font() -> Font<'static> {
        Font {
            say: &|key| key.rsplit('.').next().unwrap_or(key).to_owned(),
            width: &width,
        }
    }

    #[test]
    fn the_book_begins_as_the_original_s() {
        let book = pages(&all(), [true; 3]);
        assert_eq!(book[..2], [Page::Blank, Page::Picture]);
        assert!(matches!(book[2], Page::Text { .. }));
        let Page::Contents(sections) = &book[3] else {
            panic!("{:?}", book[3]);
        };
        assert_eq!(sections[0], ("openblocks.gui.blocks", 4));
        for &(title, page) in sections {
            assert_eq!(page % 2, 0);
            assert_eq!(book[page + 1], Page::Section(title));
        }
    }

    #[test]
    fn a_list_leads_to_the_pages_of_its_things() {
        for things in [all(), all()[20..30].to_vec()] {
            let book = pages(&things, [false; 3]);
            let mut led = 0;
            for page in &book {
                if let Page::Things(some) = page {
                    for (one, to) in some {
                        assert_eq!(book[*to], Page::Thing(*one));
                        led += 1;
                    }
                }
            }
            assert_eq!(led, things.len());
        }
    }

    #[test]
    fn things_are_sorted_by_their_names() {
        let named = |n: usize, name: &str| (DOCUMENTED[n], name.to_owned());
        let book = pages(&[named(0, "Zebra"), named(1, "Ant")], [false; 3]);
        assert_eq!(book[8], Page::Thing(DOCUMENTED[1]));
        assert_eq!(book[9], Page::Thing(DOCUMENTED[0]));
    }

    #[test]
    fn an_empty_game_and_missing_enchantments_leave_pages_out() {
        let all = pages(&[], [true; 3]);
        let none = pages(&[], [false; 3]);
        assert_eq!(all.len(), none.len() + 3);
        let two = pages(&[], [false, true, false]);
        assert_eq!(two.last(), Some(&all[all.len() - 2]));
    }

    #[test]
    fn pages_turn_in_pairs_and_stop_at_the_ends() {
        assert_eq!([turned(7, 20), turned(6, 20), turned(99, 21)], [6, 6, 20]);
        assert_eq!(turned(0, 0), 0);
        let to = |index, pages| arrows(index, pages).map(|(_, to)| to).collect::<Vec<_>>();
        assert_eq!(to(0, 20), [2]);
        assert_eq!(to(4, 20), [2, 6]);
        assert_eq!(to(18, 20), [16]);
        assert_eq!(key("key.keyboard.page.down", 18, 20), None);
        assert_eq!(key("key.keyboard.page.up", 4, 20), Some(2));
        assert_eq!(key("key.keyboard.end", 4, 20), Some(18));
        assert_eq!(key("key.keyboard.home", 4, 20), Some(0));
        assert_eq!(key("key.keyboard.e", 4, 20), None);
    }

    #[test]
    fn a_click_finds_what_is_under_it() {
        let book = pages(&all(), [true; 3]);
        assert_eq!(click(&book, 0, [385.0, 160.0]), Some(Click::Turn(2)));
        assert_eq!(click(&book, 0, [30.0, 160.0]), None);
        // The first line of the contents, on the right.
        assert_eq!(click(&book, 2, [260.0, 89.0]), Some(Click::Turn(4)));
        assert_eq!(click(&book, 2, [60.0, 89.0]), None);
        let list = 6;
        let Page::Things(some) = &book[list] else {
            panic!("{:?}", book[list]);
        };
        let [x, y] = cell(5);
        let at = [PAGES[0][0] + x + 3.0, PAGES[0][1] + y + 3.0];
        assert_eq!(click(&book, list, at), Some(Click::Turn(some[5].1)));
        let folder = |page: &Page| matches!(page, Page::Text { folder: true, .. });
        let at = book.iter().position(folder).unwrap();
        let place = [PAGES[at % 2][0] + 12.0, 150.0];
        assert_eq!(click(&book, at & !1, place), Some(Click::Folder));
        let filmed = |page: &Page| matches!(page, Page::Thing(one) if one.video.is_some());
        let at = book.iter().position(filmed).unwrap();
        let place = [PAGES[at % 2][0] + 12.0, 150.0];
        let Page::Thing(one) = book[at] else {
            panic!("{:?}", book[at]);
        };
        assert_eq!(click(&book, at & !1, place), Some(Click::Watch(one)));
    }

    #[test]
    fn lists_and_grids_fill_their_page() {
        assert_eq!(cell(0), [0.0, 0.0]);
        assert_eq!(cell(15), [156.0, 114.0]);
        assert_eq!(ingredient(4), [30.0, 40.0]);
        assert_eq!(pointed([31.0, 41.0]), Some(4));
        assert_eq!(pointed([5.0, 5.0]), None);
    }

    #[test]
    fn the_contents_end_at_one_edge() {
        let ends = |title: &str, page| {
            let [_, after] = contents(0, title, page, &font());
            after.at[0] + width(&after.text)
        };
        assert_eq!(ends("Blocks", 6), 156.0);
        assert_eq!(ends("Miscellanea", 66), 156.0);
    }

    #[test]
    fn a_page_says_its_number() {
        assert_eq!(fill("Page %d of %d", [3, 60]), "Page 3 of 60");
        assert_eq!(fill("%s/%s", [3, 60]), "3/60");
        let [left, right] = numbers(4, 21, &font());
        assert_eq!(left.at[1], right.at[1]);
    }

    #[test]
    fn long_texts_wrap_and_keep_their_style() {
        let lines = wrap("§Lbold words§R go on", 40.0, &width);
        assert_eq!(lines[0], "§Lbold");
        assert_eq!(lines[1], "§lwords§R");
        assert_eq!(lines[2], "go on");
        assert_eq!(measure("§lab§rab", &width), 26.0);
        assert_eq!(wrap("a\n\nb", 40.0, &width), ["a", "", "b"]);
    }

    #[test]
    fn a_text_without_spaces_breaks_between_its_letters() {
        let lines = wrap("这本书很长很长", 18.0, &width);
        assert_eq!(lines, ["这本书", "很长很", "长"]);
        // At a space where the line has one, however early.
        assert_eq!(wrap("a bcdef", 24.0, &width), ["a", "bcde", "f"]);
        // The space itself may be what is too much.
        assert_eq!(wrap("abcd ef", 24.0, &width), ["abcd", "ef"]);
        assert_eq!(wrap("ab  c", 16.0, &width), ["ab ", "c"]);
    }

    #[test]
    fn colours_and_styles_go_on_in_the_next_line() {
        let lines = wrap("§4§o这本书§r很长", 12.0, &width);
        assert_eq!(lines, ["§4§o这本", "§4§o书§r很", "长"]);
        assert_eq!(wrap("§l这本", 13.0, &width), ["§l这", "§l本"]);
    }

    #[test]
    fn a_line_with_room_for_no_letter_takes_one() {
        assert_eq!(wrap("§l这本", 2.0, &width), ["§l这", "§l本"]);
        assert_eq!(wrap("", 2.0, &width), [""; 0]);
    }

    #[test]
    fn every_page_stays_in_the_book() {
        let book = pages(&all(), [true; 3]);
        for page in &book {
            for line in page.lines(&font()) {
                assert!(line.at[0] >= 0.0 && line.at[1] < SIZE[1] - 15.0, "{line:?}");
            }
        }
    }

    #[test]
    fn a_cell_shows_each_of_its_items_in_time() {
        let seen: std::collections::BTreeSet<_> = (0..40).map(|n| shown(n * SHOWN, 2, 3)).collect();
        assert_eq!(seen.len(), 3);
        assert_eq!(shown(0, 0, 0), 0);
        assert_eq!(shown(5, 1, 4), shown(SHOWN - 1, 1, 4));
    }

    #[test]
    fn a_heading_wider_than_half_the_page_begins_as_if_it_were_not() {
        let at = |wide: f32| {
            let font = Font {
                say: &|key| key.to_owned(),
                width: &|text| text.chars().count() as f32 * wide / 11.0,
            };
            let lines = Page::Section("Miscellanea").lines(&font);
            assert_eq!(lines.len(), 1);
            lines[0].at
        };
        // 112 on the page, which counts as 90.
        assert_eq!(at(56.0), [45.0, 65.0]);
        assert_eq!(at(33.0), [57.0, 65.0]);
    }
}
