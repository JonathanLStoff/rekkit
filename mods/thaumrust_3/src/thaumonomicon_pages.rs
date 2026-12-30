//! The Thaumonomicon's open book (`GuiResearchRecipe`): two pages at a time, the arrows that turn them, where things
//! stand on them, and what a click does.
//!
//! Places are in GUI pixels from the pane's corner ([`origin`]) unless said otherwise. The book's picture is larger
//! than the pane and has its middle in the same place ([`book_area`]).

use std::sync::OnceLock;

use crate::research::book::{Page, Pages, parse_pages};
use crate::research::entry::Entry;

/// The size everything is placed by.
pub const PANE: [i32; 2] = [256, 181];
/// How much larger the book is drawn than the pane.
pub const BOOK_SCALE: f32 = 1.3;
/// From a left page to the right one.
pub const SIDE: i32 = 152;

/// Headings and what a recipe costs.
pub const HEADING_COLOR: u32 = 0xFF50_5050;
pub const TEXT_COLOR: u32 = 0xFF30_3030;
pub const TEXT_WIDTH: i32 = 139;
pub const TEXT_LINE: i32 = 9;

/// The page's sound, its volume and pitch.
pub const TURN_SOUND: (&str, f32, f32) = ("thaumrust_3:page", 0.66, 1.0);

/// The last line on an ingredient that has a research.
pub const CLICK_HINT: &str = "Click for research";

/// The name of the entry, over its first page.
pub mod title {
    pub const MIDDLE: i32 = 52;
    pub const DOWN: i32 = -6;
    /// A longer name is drawn smaller.
    pub const WIDEST: i32 = 130;
    /// The lines over and under it, `[x, y, width, height]`.
    pub const RULES: [[i32; 4]; 2] = [[4, -13, 96, 4], [4, 4, 96, 4]];
    /// How far it moves the first page's content down.
    pub const HEIGHT: i32 = 25;

    /// The left end, the top and the scale of a name of this width.
    pub fn place(width: i32) -> ([f32; 2], f32) {
        let scale = if width <= WIDEST {
            1.0
        } else {
            WIDEST as f32 / width as f32
        };
        let left = MIDDLE as f32 - (width / 2) as f32 * scale;
        ([left, DOWN as f32 * scale], scale)
    }
}

/// Every entry's pages, by research key.
pub fn pages() -> &'static Pages {
    static ALL: OnceLock<Pages> = OnceLock::new();
    ALL.get_or_init(|| {
        parse_pages(include_str!("research/data/pages.json"))
            .expect("pages.json is checked by a test")
    })
}

/// The pane's corner in a GUI of this size.
pub fn origin([width, height]: [f32; 2]) -> [i32; 2] {
    [(width as i32 - PANE[0]) / 2, (height as i32 - PANE[1]) / 2]
}

/// Where the book's picture goes in a GUI of this size, `[x, y, width, height]`.
pub fn book_area([width, height]: [f32; 2]) -> [f32; 4] {
    let [wide, high] = PANE.map(|length| length as f32 * BOOK_SCALE);
    [(width - wide) / 2.0, (height - high) / 2.0, wide, high]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Back,
    Forward,
}

impl Turn {
    pub const BOTH: [Self; 2] = [Self::Back, Self::Forward];
    pub const SIZE: [i32; 2] = [12, 8];

    /// The arrow's corner.
    pub fn at(self) -> [i32; 2] {
        match self {
            Self::Back => [-16, 190],
            Self::Forward => [262, 190],
        }
    }

    /// The arrow's corner in the book's picture.
    pub fn part(self) -> [i32; 2] {
        match self {
            Self::Back => [0, 184],
            Self::Forward => [12, 184],
        }
    }

    /// Whether the mouse is on the arrow: a pixel more than the picture on every side.
    pub fn is_pointed(self, mouse: [i32; 2]) -> bool {
        let [x, y] = self.at();
        inside([x - 1, y - 1], [14, 10], mouse)
    }

    /// The scale and the opacity of the arrow, which swells and fades. `ticks` is any clock of 20 a second.
    pub fn look(pointed: bool, ticks: u64) -> (f32, f32) {
        let bob = (ticks as f32 / 3.0).sin() * 0.2 + 0.1;
        let opacity = if pointed { 1.0 } else { 0.6 + bob * 2.0 };
        (1.0 + bob, opacity.clamp(0.0, 1.0))
    }
}

fn inside(at: [i32; 2], size: [i32; 2], mouse: [i32; 2]) -> bool {
    (0..2).all(|axis| (at[axis]..at[axis] + size[axis]).contains(&mouse[axis]))
}

/// Whether the mouse is on the 16 x 16 icon at this place.
pub fn on_icon(at: [i32; 2], mouse: [i32; 2]) -> bool {
    inside(at, [16, 16], mouse)
}

/// Counts the seconds a page is open, for lists of alternatives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cycle {
    count: usize,
    next_ms: Option<u64>,
}

impl Cycle {
    /// To call before each drawing. The first one starts the count at 0.
    pub fn advance(&mut self, now_ms: u64) {
        match self.next_ms {
            None => self.count = 0,
            Some(next) if next < now_ms => self.count += 1,
            Some(_) => return,
        }
        self.next_ms = Some(now_ms + 1000);
    }

    /// The alternative to show now: the first again after the last.
    pub fn shown<'a, T>(&self, alternatives: &'a [T]) -> Option<&'a T> {
        alternatives.get(self.count.checked_rem(alternatives.len())?)
    }
}

/// An entry's open book.
#[derive(Clone, Copy, Debug)]
pub struct Book {
    pub entry: &'static Entry,
    pages: &'static [Page],
    /// The page on the left, an even number.
    first: usize,
    pub cycle: Cycle,
}

impl Book {
    /// At the first page.
    pub fn open(entry: &'static Entry) -> Self {
        Self {
            entry,
            pages: pages().get(entry.key).map_or(&[], Vec::as_slice),
            first: 0,
            cycle: Cycle::default(),
        }
    }

    /// The name stands over the first page.
    pub fn has_title(&self) -> bool {
        self.first == 0
    }

    /// The pages in sight, each with the corner its content is placed from.
    pub fn shown(&self) -> impl Iterator<Item = ([i32; 2], &'static Page)> + use<> {
        let titled = self.has_title();
        let pages = self.pages.iter().skip(self.first).take(2);
        (0..).zip(pages).map(move |(side, page)| {
            let down = if titled && side == 0 {
                title::HEIGHT
            } else {
                0
            };
            ([side * SIDE, down], page)
        })
    }

    /// Whether there are pages that way; its arrow is there only then.
    pub fn can_turn(&self, turn: Turn) -> bool {
        match turn {
            Turn::Back => self.first > 0,
            Turn::Forward => self.first + 2 < self.pages.len(),
        }
    }

    /// The arrow under the mouse.
    pub fn arrow(&self, mouse: [i32; 2]) -> Option<Turn> {
        Turn::BOTH
            .into_iter()
            .find(|turn| self.can_turn(*turn) && turn.is_pointed(mouse))
    }

    /// Turns to the next two pages, whose alternatives start with the first.
    pub fn turn(&mut self, turn: Turn) {
        if self.can_turn(turn) {
            self.first = match turn {
                Turn::Back => self.first - 2,
                Turn::Forward => self.first + 2,
            };
            self.cycle = Cycle::default();
        }
    }
}

/// From a page's corner to where its text starts.
pub const TEXT_AT: [i32; 2] = [-15, -10];
/// From a page's corner to where a recipe page's own places are counted from.
pub const RECIPE_AT: [i32; 2] = [-4, -8];
/// The middle of a recipe page's heading, from [`RECIPE_AT`].
pub const HEADING_MIDDLE: i32 = 56;

/// The crucible page. Places are from [`RECIPE_AT`].
pub mod crucible {
    /// The crucible in the overlay picture, `[x, y, width, height]`; drawn at double size.
    pub const PICTURE: [i32; 4] = [0, 3, 56, 64];
    pub const PICTURE_AT: [i32; 2] = [0, 28];
    pub const RESULT_AT: [i32; 2] = [48, 36];
    pub const COST_AT: [i32; 2] = [76, 41];

    pub fn cost_line(vis: u32) -> String {
        format!("{vis} vis")
    }

    /// Where each of `count` aspects goes: three to a row, the last row in the middle. With four to six the last row
    /// starts at the left, as in the original.
    pub fn aspects_at(count: usize) -> impl Iterator<Item = [i32; 2]> {
        let count = count as i32;
        let last_row = (count - 1) / 3;
        let shift = (3 - count % 3) * 10;
        (0..count).map(move |index| {
            let (row, column) = (index / 3, index % 3);
            let shifted = row >= last_row && (last_row > 1 || count < 3);
            let shift = if shifted { shift } else { 0 };
            [28 + column * 20 + shift, 96 - 10 * last_row + row * 20]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::book::Kind;
    use crate::research::{TABLES, entries_a};

    fn entry_with(count: impl Fn(usize) -> bool) -> &'static Entry {
        TABLES
            .into_iter()
            .flatten()
            .find(|entry| count(pages()[entry.key].len()))
            .expect("an entry with that many pages")
    }

    #[test]
    fn every_entry_has_pages() {
        for entry in TABLES.into_iter().flatten() {
            assert!(!pages()[entry.key].is_empty(), "{}", entry.key);
            assert_eq!(Book::open(entry).pages, pages()[entry.key]);
        }
    }

    #[test]
    fn the_book_is_larger_than_the_pane_and_in_the_middle() {
        assert_eq!(origin([427.0, 240.0]), [85, 29]);
        let [x, y, width, height] = book_area([427.0, 240.0]);
        for (is, should) in [(x, 47.1), (y, 2.35), (width, 332.8), (height, 235.3)] {
            assert!((is - should).abs() < 0.01, "{is} {should}");
        }
    }

    #[test]
    fn arrows_turn_two_pages_and_stop_at_the_ends() {
        let mut book = Book::open(entry_with(|count| count == 3 || count == 4));
        let (forward, back) = ([262, 190], [-16, 190]);
        assert_eq!(book.arrow(forward), Some(Turn::Forward));
        assert_eq!(book.arrow(back), None);
        book.turn(Turn::Back);
        assert!(book.has_title());
        book.turn(Turn::Forward);
        assert!(!book.has_title());
        assert_eq!(book.arrow(forward), None);
        assert_eq!(book.arrow(back), Some(Turn::Back));
        book.turn(Turn::Forward);
        assert_eq!(book.first, 2);
        book.turn(Turn::Back);
        assert_eq!(book.first, 0);
        let short = Book::open(entry_with(|count| count <= 2));
        assert_eq!(short.arrow(forward), None);
    }

    #[test]
    fn an_arrow_is_hit_a_pixel_around_it() {
        for (mouse, hit) in [
            ([261, 189], true),
            ([274, 198], true),
            ([260, 189], false),
            ([275, 198], false),
            ([274, 199], false),
        ] {
            assert_eq!(Turn::Forward.is_pointed(mouse), hit, "{mouse:?}");
        }
        assert!(Turn::Back.is_pointed([-17, 189]));
        assert!(Turn::Back.is_pointed([-4, 198]));
        assert!(!Turn::Back.is_pointed([-3, 198]));
    }

    #[test]
    fn an_arrow_swells_and_fades_unless_pointed_at() {
        assert_eq!(Turn::look(true, 0), (1.1, 1.0));
        let (scale, opacity) = Turn::look(false, 0);
        assert!((scale - 1.1).abs() < 1e-6 && (opacity - 0.8).abs() < 1e-6);
        for ticks in 0..60 {
            let (scale, opacity) = Turn::look(false, ticks);
            assert!((0.9..=1.3001).contains(&scale));
            assert!((0.3999..=1.0).contains(&opacity));
        }
    }

    #[test]
    fn two_pages_are_in_sight_the_first_under_the_name() {
        let mut book = Book::open(entry_with(|count| count == 3));
        let at = |book: &Book| book.shown().map(|(at, _)| at).collect::<Vec<_>>();
        assert_eq!(at(&book), [[0, 25], [152, 0]]);
        book.turn(Turn::Forward);
        assert_eq!(at(&book), [[0, 0]]);
        let last = book.shown().next().map(|(_, page)| page);
        assert_eq!(last, pages()[book.entry.key].last());
    }

    #[test]
    fn a_long_name_is_drawn_smaller() {
        assert_eq!(title::place(101), ([2.0, -6.0], 1.0));
        assert_eq!(title::place(130), ([-13.0, -6.0], 1.0));
        assert_eq!(title::place(260), ([-13.0, -3.0], 0.5));
    }

    #[test]
    fn alternatives_change_every_second_and_start_again_on_a_new_page() {
        let mut cycle = Cycle::default();
        let mut shown = |now_ms| {
            cycle.advance(now_ms);
            cycle.shown(&["a", "b", "c"]).copied().unwrap()
        };
        let times = [5_000, 5_500, 6_000, 6_001, 7_001, 7_002, 8_003];
        assert_eq!(times.map(&mut shown), ["a", "a", "a", "b", "b", "c", "a"]);
        assert_eq!(cycle.shown::<u8>(&[]), None);

        let mut book = Book::open(entry_with(|count| count >= 3));
        book.cycle.advance(0);
        book.cycle.advance(1_001);
        assert_eq!(book.cycle.shown(&[0, 1]), Some(&1));
        book.turn(Turn::Forward);
        book.cycle.advance(1_002);
        assert_eq!(book.cycle.shown(&[0, 1]), Some(&0));
    }

    #[test]
    fn aspects_stand_in_rows_of_three() {
        let at = |count| crucible::aspects_at(count).collect::<Vec<_>>();
        assert!(at(0).is_empty());
        assert_eq!(at(1), [[48, 96]]);
        assert_eq!(at(2), [[38, 96], [58, 96]]);
        assert_eq!(at(3), [[28, 96], [48, 96], [68, 96]]);
        assert_eq!(at(4)[3], [28, 106]);
        assert_eq!(at(7)[0], [28, 76]);
        assert_eq!(at(7)[6], [48, 116]);
        assert_eq!(crucible::cost_line(25), "25 vis");
    }

    #[test]
    fn crucible_pages_name_the_crucible() {
        let recipes = pages().values().flatten().filter_map(Page::recipe);
        assert!(
            recipes
                .clone()
                .any(|recipe| recipe == (Kind::Crucible, "NITOR"))
        );
        assert_eq!(Kind::Crucible.title(), "Crucible");
        assert!(!entries_a::ENTRIES.is_empty());
    }

    #[test]
    fn an_icon_is_sixteen_pixels() {
        assert!(on_icon([10, 20], [10, 20]) && on_icon([10, 20], [25, 35]));
        assert!(!on_icon([10, 20], [26, 20]) && !on_icon([10, 20], [10, 19]));
    }
}
