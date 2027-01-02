//! The item list, its search and the panel's paging: `ItemList` (`ItemList.java:17-77`), `ItemPanel`
//! (`ItemPanel.java:25-33`, `:237-265`). Plain strings and numbers; the stacks stay in the hooks.

/// The width and height of one item cell in GUI pixels.
pub const CELL: f32 = 18.0;

/// One item the panel can list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The text id, `namespace:name`.
    pub id: String,
    /// The hover name, lower-cased for the search.
    pub name: String,
    /// Position in the creative catalog's Search tab.
    pub order: usize,
    /// The subsets (creative tabs, by key) the item is in: `@key` searches them.
    pub subsets: Vec<String>,
}

/// Columns, rows and the margins the leftover pixels leave, from `ItemPanel.resize`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    /// Half of the pixels the cells leave over, on each side: x, y.
    pub margin: [f32; 2],
}

impl Grid {
    pub fn new(width: f32, height: f32) -> Self {
        let cols = (width / CELL).max(0.0) as usize;
        let rows = (height / CELL).max(0.0) as usize;
        let margin = [
            ((width - cols as f32 * CELL) / 2.0).max(0.0),
            ((height - rows as f32 * CELL) / 2.0).max(0.0),
        ];
        Grid { cols, rows, margin }
    }

    pub fn per_page(&self) -> usize {
        self.cols * self.rows
    }

    /// `ceil(visible / per_page)`, 0 with no cells or no items.
    pub fn pages(&self, visible: usize) -> usize {
        match self.per_page() {
            0 => 0,
            per => visible.div_ceil(per),
        }
    }
}

/// The page `step` pages away from `page`, wrapping at both ends (`ItemPanel.setPage`, `:259-265`).
pub fn turn(page: i64, step: i64, pages: usize) -> usize {
    if pages == 0 {
        return 0;
    }
    (page + step).rem_euclid(pages as i64) as usize
}

/// The cell index in the page under `px`, given the grid's top left `origin`; None outside the cells.
pub fn cell_at(grid: Grid, origin: [f32; 2], px: [f32; 2]) -> Option<usize> {
    let x = px[0] - origin[0] - grid.margin[0];
    let y = px[1] - origin[1] - grid.margin[1];
    if x < 0.0 || y < 0.0 {
        return None;
    }
    let (col, row) = ((x / CELL) as usize, (y / CELL) as usize);
    (col < grid.cols && row < grid.rows).then_some(row * grid.cols + col)
}

/// Whether `entry` matches the search `expr` (`ItemList.getSearchMatcher`, `ItemList.java:17-37`, `:76-77`).
/// Empty matches all. `?` is one character and `*` one or more; other regex marks are plain text.
/// `@key` matches the items of that subset (`DropDownFile.getTag`, `ItemList.java:21-22`).
/// shortcut: subsets are the creative tabs (keys: the tab name, lower-cased, spaces as `_`), not the original's tree; a bad regex is not reproduced.
pub fn matches(expr: &str, entry: &Entry) -> bool {
    if expr.is_empty() {
        return true;
    }
    if expr.len() > 1 && expr.starts_with('@') {
        let key = expr[1..].to_lowercase();
        return entry.subsets.contains(&key);
    }
    let pattern: Vec<char> = expr
        .chars()
        .filter(|&c| c != '.')
        .flat_map(char::to_lowercase)
        .collect();
    let name: Vec<char> = entry.name.chars().collect();
    (0..=name.len()).any(|start| glob(&pattern, &name[start..]))
}

/// Anchored match of `pattern` at the start of `text`; the caller searches every start.
fn glob(pattern: &[char], text: &[char]) -> bool {
    match pattern.split_first() {
        None => true,
        Some((&'?', rest)) => text.split_first().is_some_and(|(_, tail)| glob(rest, tail)),
        Some((&'*', rest)) => (1..=text.len()).any(|k| glob(rest, &text[k..])),
        Some((&c, rest)) => text
            .split_first()
            .is_some_and(|(&t, tail)| t == c && glob(rest, tail)),
    }
}

/// Indexes of the entries shown for `expr`, in catalog order, without the hidden ones.
pub fn visible(entries: &[Entry], expr: &str, hidden: impl Fn(&str) -> bool) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| !hidden(&e.id) && matches(expr, e))
        .map(|(i, _)| i)
        .collect()
}
