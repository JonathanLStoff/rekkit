//! The Thaumonomicon's research map (`GuiResearchWindow`): dragging, what is drawn where and how bright, the box
//! under the mouse. Positions are GUI pixels from the window's top left corner unless said otherwise.

use crate::research::entry::{Entry, Metal};
use crate::research::known::Known;
use crate::research::list::{Bounds, ResearchList};

/// Width and height of the window.
pub const SIZE: [i32; 2] = [256, 230];
/// The part of the window that shows the map: x, y, width, height.
pub const VIEW: [i32; 4] = [16, 17, 224, 196];
/// Where the mouse drags the map; 8 pixels more on the left and 8 fewer on the right than [`VIEW`], as in the
/// original.
const DRAG_AREA: [i32; 4] = [8, 17, 224, 196];
/// One research per cell of this size.
const CELL: i32 = 24;
/// From the map's corner to the middle of the cell it is centred on.
const CENTRE: [f64; 2] = [82.0, 70.0];
/// The column and row the map opens at the first time.
pub const FIRST_CELL: [i32; 2] = [-5, -6];

pub const FRAME_SIZE: i32 = 26;
const FRAME_ROW: i32 = 230;
const ICON_INSET: i32 = 3;
/// How far right of and below a research's corner the mouse still points at it.
const POINTED: i32 = 22;

const WHITE: u32 = 0xFFFF_FFFF;
const LINE_FINISHED: u32 = 0xFF70_7070;
const LINE_LOCKED: u32 = 0xFF00_0000;
const LINE_OPEN: u32 = 0x0000_FF00;

/// How far the map can be dragged: the smallest offset, and one more than the largest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    min: [i32; 2],
    end: [i32; 2],
}

impl Limits {
    pub fn new(bounds: Bounds) -> Self {
        Self {
            min: [bounds.min_column * CELL - 85, bounds.min_row * CELL - 112],
            end: [bounds.max_column * CELL - 112, bounds.max_row * CELL - 61],
        }
    }

    /// The end wins if the two cross, as in the original.
    fn clamp(&self, axis: usize, value: i32) -> i32 {
        value.max(self.min[axis]).min(self.end[axis] - 1)
    }

    /// The part of the background picture (256 x 256 units) shown at an offset: x, y, width, height. It moves
    /// slower than the map.
    pub fn background(&self, offset: [i32; 2]) -> [i32; 4] {
        let part = |axis: usize, range: f32| {
            let whole = (self.min[axis] - self.end[axis]).abs() as f32;
            ((offset[axis] - self.min[axis]) as f32 / whole * range) as i32 / 2
        };
        [part(0, 288.0), part(1, 316.0), VIEW[2] / 2, VIEW[3] / 2]
    }
}

fn inside([x, y, width, height]: [i32; 4], at: [i32; 2]) -> bool {
    (x..x + width).contains(&at[0]) && (y..y + height).contains(&at[1])
}

/// Where the map is dragged to. Offsets are map pixels at the view's top left corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Map {
    limits: Limits,
    at: [f64; 2],
    /// `at` one tick ago.
    before: [f64; 2],
    /// Where the map glides to when it was dragged past its limits.
    target: [f64; 2],
    /// The mouse when the map last followed it, while the button is held.
    grabbed: Option<[i32; 2]>,
}

impl Map {
    fn at(limits: Limits, at: [f64; 2]) -> Self {
        Self {
            limits,
            at,
            before: at,
            target: at,
            grabbed: None,
        }
    }

    /// Opened from the book, centred on a column and row.
    pub fn open(limits: Limits, cell: [i32; 2]) -> Self {
        let at = [0, 1].map(|axis| f64::from(cell[axis] * CELL) - CENTRE[axis]);
        Self::at(limits, at)
    }

    /// Opened again from a research's pages: just where it was, at rest.
    pub fn reopened(&self) -> Self {
        Self::at(self.limits, self.at)
    }

    /// The column and row at which the next map opens once this one is closed.
    pub fn cell(&self) -> [i32; 2] {
        [0, 1].map(|axis| ((self.at[axis] + CENTRE[axis]) / f64::from(CELL)) as i32)
    }

    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// The mouse is at `mouse` with its left button down. The first call after [`Self::release`] only takes hold.
    pub fn drag(&mut self, mouse: [i32; 2]) {
        if inside(DRAG_AREA, mouse) {
            if let Some(last) = self.grabbed {
                for (axis, at) in self.at.iter_mut().enumerate() {
                    *at -= f64::from(mouse[axis] - last[axis]);
                }
                self.before = self.at;
                self.target = self.at;
            }
            self.grabbed = Some(mouse);
        }
        for (axis, target) in self.target.iter_mut().enumerate() {
            let min = f64::from(self.limits.min[axis]);
            let end = f64::from(self.limits.end[axis]);
            *target = target.max(min);
            if *target >= end {
                *target = end - 1.0;
            }
        }
    }

    pub fn release(&mut self) {
        self.grabbed = None;
    }

    /// Once a client tick: glides back inside the limits.
    pub fn tick(&mut self) {
        self.before = self.at;
        let way = [0, 1].map(|axis| self.target[axis] - self.at[axis]);
        let near = way[0] * way[0] + way[1] * way[1] < 4.0;
        let share = if near { 1.0 } else { 0.85 };
        for (at, way) in self.at.iter_mut().zip(way) {
            *at += way * share;
        }
    }

    /// The offset to draw, `partial` of a tick after the last one.
    pub fn offset(&self, partial: f32) -> [i32; 2] {
        [0, 1].map(|axis| {
            let way = (self.at[axis] - self.before[axis]) * f64::from(partial);
            let at = (self.before[axis] + way).floor() as i32;
            self.limits.clamp(axis, at)
        })
    }
}

/// The wave behind all pulsing, from the clock in milliseconds: 0.6 s long, -1 to 1.
fn wave(now_ms: u64) -> f64 {
    ((now_ms % 600) as f64 / 600.0 * std::f64::consts::PI * 2.0).sin()
}

/// Opaque grey: `brightness` 0 to 1 in all three colours.
fn grey(brightness: f32) -> u32 {
    let part = (brightness * 255.0).round() as u32;
    0xFF00_0000 | part << 16 | part << 8 | part
}

/// Two straight pieces that join a research with a parent or a sibling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    from: [i32; 2],
    to: [i32; 2],
    pub color: u32,
}

impl Line {
    /// The pieces to fill, as x, y, width, height: along the row of `from`, then along the column of `to`. The
    /// second has no height between neighbouring or equal rows.
    pub fn pieces(&self) -> [[i32; 4]; 2] {
        let ([x0, y0], [x1, y1]) = (self.from, self.to);
        [
            [x0.min(x1), y0, (x1 - x0).abs() + 1, 1],
            [x1, y0.min(y1) + 1, 1, ((y1 - y0).abs() - 1).max(0)],
        ]
    }
}

/// The corner of an entry's cell.
fn corner(entry: &Entry, offset: [i32; 2]) -> [i32; 2] {
    [
        entry.column * CELL - offset[0] + VIEW[0],
        entry.row * CELL - offset[1] + VIEW[1],
    ]
}

/// The lines, in the order they are drawn. Only a finished or a not hidden research draws its own.
pub fn lines(list: &ResearchList, known: &Known, offset: [i32; 2], now_ms: u64) -> Vec<Line> {
    let open_alpha = if wave(now_ms) > 0.6 { 255 } else { 130 };
    let mut lines = Vec::new();
    for entry in list.iter() {
        let finished = known.contains(entry.key);
        if !finished && entry.hidden {
            continue;
        }
        let parents = entry.parents.iter().filter_map(|key| list.get(key));
        // A sibling that is a child too has its line already.
        let siblings = entry.siblings.iter().filter_map(|key| list.get(key));
        let siblings = siblings.filter(|sibling| !sibling.parents.contains(&entry.key));
        for other in parents.chain(siblings) {
            let color = if finished {
                LINE_FINISHED
            } else if known.contains(other.key) {
                LINE_OPEN | open_alpha << 24
            } else {
                LINE_LOCKED
            };
            let middle = |entry| corner(entry, offset).map(|at| at + 11);
            lines.push(Line {
                from: middle(entry),
                to: middle(other),
                color,
            });
        }
    }
    lines
}

/// A research on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub entry: &'static Entry,
    corner: [i32; 2],
    /// The colour its frame is multiplied by.
    pub frame_tint: u32,
    /// The colour an icon from the icon sheet is multiplied by.
    pub icon_tint: u32,
    /// The same for an icon that is an item.
    pub item_tint: u32,
}

impl Node {
    pub fn frame_at(&self) -> [i32; 2] {
        self.corner.map(|at| at - 2)
    }

    pub fn icon_at(&self) -> [i32; 2] {
        self.corner.map(|at| at + ICON_INSET)
    }

    /// The corners in the window's picture of the frames to draw, one over the other.
    pub fn frames(&self) -> impl Iterator<Item = [i32; 2]> {
        let kind = if self.entry.stub {
            54
        } else if self.entry.lost {
            86
        } else {
            0
        };
        let special = self.entry.special.then_some(26);
        [Some(kind), special]
            .into_iter()
            .flatten()
            .map(|x| [x, FRAME_ROW])
    }
}

/// What is drawn of the entries, in order. A hidden research is there only once finished.
pub fn nodes(list: &ResearchList, known: &Known, offset: [i32; 2], now_ms: u64) -> Vec<Node> {
    let shown = list.iter().filter(|entry| {
        let x = entry.column * CELL - offset[0];
        let y = entry.row * CELL - offset[1];
        (-CELL..=VIEW[2]).contains(&x) && (-CELL..=VIEW[3]).contains(&y)
    });
    let shown = shown.filter(|entry| known.contains(entry.key) || !entry.hidden);
    shown
        .map(|entry| {
            let can_learn = known.has_requirements(list, entry.key);
            let brightness = if known.contains(entry.key) {
                1.0
            } else if !can_learn {
                0.3
            } else if wave(now_ms) < 0.6 {
                0.6
            } else {
                0.8
            };
            let locked = grey(0.1);
            Node {
                entry,
                corner: corner(entry, offset),
                frame_tint: grey(brightness),
                icon_tint: if can_learn { grey(brightness) } else { locked },
                item_tint: if can_learn { WHITE } else { locked },
            }
        })
        .collect()
}

/// The research under the mouse: the one drawn last.
pub fn pointed(nodes: &[Node], mouse: [i32; 2]) -> Option<&'static Entry> {
    if !inside(VIEW, mouse) {
        return None;
    }
    let under = |node: &&Node| {
        let [x, y] = node.corner;
        (x..=x + POINTED).contains(&mouse[0]) && (y..=y + POINTED).contains(&mouse[1])
    };
    nodes.iter().rev().find(under).map(|node| node.entry)
}

/// The box beside the mouse. Its first line is the name, then comes the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tip {
    /// Whether the name and the popup text are in the enchanting table's alphabet.
    pub galactic: bool,
    /// Whether the text is the research's popup text; else it is [`Tip::MISSING`], in normal letters.
    pub popup_text: bool,
    /// Whether [`Tip::COMPLETED`] ends it.
    pub completed: bool,
    pub name_color: u32,
    pub text_color: u32,
}

impl Tip {
    pub const MISSING: &'static str = "Missing research";
    pub const COMPLETED: &'static str = "Research Completed!";
    pub const COMPLETED_COLOR: u32 = 0xFF90_90FF;
    pub const BACKGROUND: u32 = 0xC000_0000;
    /// From the mouse to the name.
    pub const AT: [i32; 2] = [12, -4];
    /// From the name to the text.
    pub const TEXT_DOWN: i32 = 12;
    pub const LINE: i32 = 9;
    const MARGIN: i32 = 3;

    pub fn new(list: &ResearchList, known: &Known, entry: &Entry) -> Self {
        let finished = known.contains(entry.key);
        let can_learn = known.has_requirements(list, entry.key);
        Self {
            galactic: !finished,
            popup_text: can_learn,
            completed: can_learn && finished,
            name_color: match (can_learn, entry.special) {
                (true, true) => 0xFFFF_FF80,
                (true, false) => WHITE,
                (false, true) => 0xFF80_8040,
                (false, false) => 0xFF80_8080,
            },
            text_color: if can_learn { 0xFFA0_A0A0 } else { 0xFF70_5050 },
        }
    }

    /// The width the text is broken at: the name's, or without the needed research the popup text's, though that
    /// is not shown (as in the original).
    pub fn width(&self, name: i32, popup_text: i32) -> i32 {
        let line = if self.popup_text { name } else { popup_text };
        line.max(120)
    }

    /// From the name to [`Tip::COMPLETED`], below a text of so many lines.
    pub fn completed_down(lines: i32) -> i32 {
        lines * Self::LINE + 16
    }

    /// The box around it all as x, y, width, height, from the name's corner.
    pub fn area(&self, width: i32, lines: i32) -> [i32; 4] {
        let completed = if self.completed { 12 } else { 0 };
        let height = lines * Self::LINE + completed + Self::TEXT_DOWN;
        let around = 2 * Self::MARGIN;
        [
            -Self::MARGIN,
            -Self::MARGIN,
            width + around,
            height + around,
        ]
    }
}

/// Where to look, in this order, for a metal's icon if the item its entry names is of a mod that is not there.
pub fn icon_tags(metal: Metal) -> [&'static str; 2] {
    match metal {
        Metal::Copper => ["c:nuggets/copper", "c:ingots/copper"],
        Metal::Tin => ["c:nuggets/tin", "c:ingots/tin"],
        Metal::Silver => ["c:nuggets/silver", "c:ingots/silver"],
        Metal::Lead => ["c:nuggets/lead", "c:ingots/lead"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::entry::Icon;
    use crate::research::research_list;

    const ICON: Icon = Icon::Index(0);
    const TABLE: &[Entry] = &[
        Entry::new("ROOT", &[], 0, 0, ICON).siblings(&["CHILD", "PAL"]),
        Entry::new("CHILD", &[], 2, 3, ICON).parents(&["ROOT"]),
        Entry::new("PAL", &[], -1, 0, ICON).special(),
        Entry::new("SECRET", &[], 0, 2, ICON)
            .parents(&["ROOT"])
            .hidden(),
        Entry::new("DEEP", &[], 4, 0, ICON)
            .hidden_parents(&["CHILD"])
            .special()
            .stub(),
        Entry::new("LOST", &[], 5, 0, ICON).lost(),
    ];

    /// Between 0.6 and 1 of the wave, and below.
    const HIGH: u64 = 150;
    const LOW: u64 = 0;

    fn list() -> ResearchList {
        ResearchList::build(&[TABLE], &[]).unwrap()
    }

    fn known(keys: &[&str]) -> Known {
        let keys: Vec<String> = keys.iter().map(|key| key.to_string()).collect();
        keys.into()
    }

    fn limits() -> Limits {
        Limits::new(Bounds {
            min_column: -10,
            min_row: -10,
            max_column: 10,
            max_row: 10,
        })
    }

    fn node(keys: &[&str], key: &str, now_ms: u64) -> Option<Node> {
        let nodes = nodes(&list(), &known(keys), [0, 0], now_ms);
        nodes.into_iter().find(|node| node.entry.key == key)
    }

    #[test]
    fn opens_with_the_cell_in_the_middle_and_closes_at_it() {
        let map = Map::open(limits(), [3, 2]);
        assert_eq!(map.offset(1.0), [-10, -22]);
        assert_eq!(map.cell(), [3, 2]);
        for cell in [FIRST_CELL, [0, 0], [-3, 4]] {
            assert_eq!(Map::open(limits(), cell).cell(), cell);
        }
    }

    #[test]
    fn the_contracts_clicks_hit_nitor() {
        let list = research_list(&[]);
        let nitor = list.get("NITOR").unwrap();
        let map = Map::open(Limits::new(list.bounds()), [nitor.column, nitor.row]);
        let nodes = nodes(&list, &known(&[]), map.offset(1.0), LOW);
        assert_eq!(pointed(&nodes, [109, 98]).unwrap().key, "NITOR");
    }

    #[test]
    fn every_research_can_be_brought_into_view() {
        let list = research_list(&Metal::ALL);
        let limits = Limits::new(list.bounds());
        for entry in list.iter() {
            let offset = Map::open(limits, [entry.column, entry.row]).offset(1.0);
            let middle = corner(entry, offset).map(|at| at + 11);
            assert!(inside(VIEW, middle), "{} is at {middle:?}", entry.key);
        }
    }

    #[test]
    fn follows_the_mouse_only_while_held_and_inside() {
        let mut map = Map::open(limits(), [0, 0]);
        let start = map.offset(1.0);
        map.drag([100, 100]);
        assert_eq!(map.offset(1.0), start);
        map.drag([90, 105]);
        assert_eq!(map.offset(1.0), [start[0] + 10, start[1] - 5]);
        assert_eq!(map.offset(0.0), map.offset(1.0));
        // Outside, the map waits and then catches up.
        map.drag([90, 220]);
        assert_eq!(map.offset(1.0), [start[0] + 10, start[1] - 5]);
        map.drag([90, 100]);
        assert_eq!(map.offset(1.0), [start[0] + 10, start[1]]);
        map.release();
        map.drag([200, 200]);
        assert_eq!(map.offset(1.0), [start[0] + 10, start[1]]);
        // Not the same area as the view.
        assert!(inside(DRAG_AREA, [8, 17]) && !inside(VIEW, [8, 17]));
        assert!(!inside(DRAG_AREA, [232, 17]) && inside(VIEW, [232, 17]));
    }

    #[test]
    fn dragged_past_a_limit_it_glides_back() {
        for (step, wanted) in [(100, [-325, -352]), (-100, [127, 178])] {
            let mut map = Map::open(limits(), [0, 0]);
            for _ in 0..10 {
                map.release();
                map.drag([120, 110]);
                map.drag([120 + step, 110 + step * 9 / 10]);
            }
            assert_eq!(map.offset(1.0), wanted, "is never drawn past it");
            assert_ne!(map.at, wanted.map(f64::from));
            for _ in 0..10 {
                map.tick();
            }
            assert_eq!(map.at, wanted.map(f64::from));
            assert_eq!(map.reopened().offset(0.0), wanted);
        }
    }

    #[test]
    fn a_tick_goes_most_of_the_way_and_is_drawn_smoothly() {
        let mut map = Map::open(limits(), [0, 0]);
        map.at = [0.0, 0.0];
        map.target = [100.0, 0.0];
        map.tick();
        assert_eq!(map.at, [85.0, 0.0]);
        assert_eq!(map.offset(0.0), [0, 0]);
        assert_eq!(map.offset(0.5), [42, 0]);
        map.at = [98.5, 0.0];
        map.tick();
        assert_eq!(map.at, [100.0, 0.0]);
    }

    #[test]
    fn back_from_the_pages_it_is_where_it_was() {
        let mut map = Map::open(limits(), [0, 0]);
        map.drag([100, 100]);
        map.drag([93, 100]);
        let again = map.reopened();
        assert_eq!(again.offset(1.0), map.offset(1.0));
        assert_eq!(again.grabbed, None);
    }

    #[test]
    fn the_background_goes_from_corner_to_corner_of_its_picture() {
        let limits = limits();
        assert_eq!(limits.background(limits.min), [0, 0, 112, 98]);
        let last = limits.background(limits.end.map(|end| end - 1));
        assert_eq!(last, [143, 157, 112, 98]);
        assert_eq!(limits.background(limits.end), [144, 158, 112, 98]);
    }

    #[test]
    fn brightness_by_state() {
        let of = |keys: &[&str], key, now| {
            let node = node(keys, key, now).unwrap();
            [node.frame_tint, node.icon_tint, node.item_tint]
        };
        assert_eq!(of(&["ROOT"], "ROOT", LOW), [WHITE; 3]);
        assert_eq!(of(&[], "ROOT", LOW), [0xFF99_9999, 0xFF99_9999, WHITE]);
        assert_eq!(of(&[], "ROOT", HIGH), [0xFFCC_CCCC, 0xFFCC_CCCC, WHITE]);
        let locked = [0xFF4D_4D4D, 0xFF1A_1A1A, 0xFF1A_1A1A];
        assert_eq!(of(&[], "CHILD", HIGH), locked);
        assert_eq!(of(&["ROOT"], "DEEP", LOW), locked, "a hidden parent counts");
        // Finished without its parent, which a command can do.
        let odd = [WHITE, 0xFF1A_1A1A, 0xFF1A_1A1A];
        assert_eq!(of(&["CHILD"], "CHILD", LOW), odd);
    }

    #[test]
    fn a_hidden_research_shows_only_once_finished() {
        assert!(node(&["ROOT"], "SECRET", LOW).is_none());
        assert!(node(&["SECRET"], "SECRET", LOW).is_some());
        let list = research_list(&[]);
        let tallow = list.get("TALLOW").unwrap();
        assert_eq!((tallow.column, tallow.row, tallow.hidden), (7, 3, true));
    }

    #[test]
    fn frames_by_kind() {
        let frames = |key| node(&[], key, LOW).unwrap().frames().collect::<Vec<_>>();
        assert_eq!(frames("ROOT"), [[0, 230]]);
        assert_eq!(frames("PAL"), [[0, 230], [26, 230]]);
        assert_eq!(frames("DEEP"), [[54, 230], [26, 230]]);
        assert_eq!(frames("LOST"), [[86, 230]]);
        let root = node(&[], "ROOT", LOW).unwrap();
        assert_eq!((root.frame_at(), root.icon_at()), ([14, 15], [19, 20]));
    }

    #[test]
    fn far_ones_are_not_drawn() {
        let shown = |offset| {
            let nodes = nodes(&list(), &known(&[]), offset, LOW);
            nodes.iter().any(|node| node.entry.key == "ROOT")
        };
        assert!(shown([24, 24]) && shown([-224, -196]));
        assert!(!shown([25, 0]) && !shown([0, 25]));
        assert!(!shown([-225, 0]) && !shown([0, -197]));
    }

    #[test]
    fn lines_by_state() {
        let colors = |keys: &[&str], now| {
            let lines = lines(&list(), &known(keys), [0, 0], now);
            lines.iter().map(|line| line.color).collect::<Vec<_>>()
        };
        // ROOT to PAL, then CHILD to ROOT; not a second one from ROOT to its child, nor one from SECRET.
        assert_eq!(colors(&[], LOW), [LINE_LOCKED, LINE_LOCKED]);
        assert_eq!(colors(&["ROOT"], LOW), [LINE_FINISHED, 0x8200_FF00]);
        assert_eq!(colors(&["ROOT"], HIGH), [LINE_FINISHED, 0xFF00_FF00]);
        assert_eq!(colors(&["PAL"], HIGH), [0xFF00_FF00, LINE_LOCKED]);
        assert_eq!(colors(&["ROOT", "SECRET"], LOW).len(), 3);
    }

    #[test]
    fn a_line_goes_along_its_row_then_the_others_column() {
        let lines = lines(&list(), &known(&[]), [0, 0], LOW);
        // From CHILD at column 2, row 3 to ROOT at 0, 0.
        assert_eq!(lines[1].pieces(), [[27, 100, 49, 1], [27, 29, 1, 71]]);
        // Along one row the second piece is empty.
        assert_eq!(lines[0].pieces()[1][3], 0);
    }

    #[test]
    fn the_mouse_points_at_a_cell_inside_the_view() {
        let nodes = nodes(&list(), &known(&[]), [0, 0], LOW);
        let key = |mouse| pointed(&nodes, mouse).map(|entry| entry.key);
        assert_eq!(key([16, 17]), Some("ROOT"));
        assert_eq!(key([38, 39]), Some("ROOT"));
        assert_eq!(key([39, 17]), None);
        assert_eq!(key([15, 17]), None, "PAL is there, but outside the view");
    }

    #[test]
    fn the_box_of_a_finished_an_open_and_a_locked_one() {
        let list = list();
        let tip = |keys: &[&str], key| Tip::new(&list, &known(keys), list.get(key).unwrap());

        let finished = tip(&["ROOT"], "ROOT");
        assert!(!finished.galactic && finished.popup_text && finished.completed);
        assert_eq!(finished.name_color, 0xFFFF_FFFF);
        assert_eq!(finished.text_color, 0xFFA0_A0A0);
        assert_eq!(finished.area(120, 2), [-3, -3, 126, 48]);
        assert_eq!(Tip::completed_down(2), 34);

        let open = tip(&[], "PAL");
        assert!(open.galactic && open.popup_text && !open.completed);
        assert_eq!(open.name_color, 0xFFFF_FF80);
        assert_eq!(open.area(130, 1), [-3, -3, 136, 27]);
        assert_eq!((open.width(150, 300), open.width(20, 300)), (150, 120));

        let locked = tip(&[], "DEEP");
        assert!(locked.galactic && !locked.popup_text && !locked.completed);
        assert_eq!(locked.name_color, 0xFF80_8040);
        assert_eq!(locked.text_color, 0xFF70_5050);
        assert_eq!(locked.width(150, 300), 300);
        assert_eq!(tip(&[], "CHILD").name_color, 0xFF80_8080);
    }

    #[test]
    fn a_second_player_sees_the_map_of_their_own_research() {
        let list = list();
        let (first, second) = (known(&["ROOT"]), known(&[]));
        let root = list.get("ROOT").unwrap();
        assert!(Tip::new(&list, &first, root).completed);
        assert!(!Tip::new(&list, &second, root).completed);
    }
}
