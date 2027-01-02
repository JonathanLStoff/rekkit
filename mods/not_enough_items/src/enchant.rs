//! The enchantment window's rules (`ContainerEnchantmentModifier.java:110-221`, `GuiEnchantmentModifier.java:54-67`):
//! which enchantments a tool shows and in what state, the level range, and what a click and the server's change do.

/// The level chooser's range (`GuiEnchantmentModifier.changeLevel`: "<" is off at 1, ">" at 10).
pub const LEVEL_MIN: u32 = 1;
pub const LEVEL_MAX: u32 = 10;
/// Where the chooser starts (`ContainerEnchantmentModifier.level`, :9).
pub const LEVEL_START: u32 = 5;
/// Rows shown at once; a longer list scrolls (`hasScrollBar`: more than 3 rows).
pub const ROWS_SHOWN: usize = 3;

/// A row's state (`EnchantmentHash.state`): 0 free to add, 1 conflicts with the tool (locked), 2 on the tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Free,
    Conflict,
    On,
}

/// One row: the enchantment, its state, and the level it shows (the tool's when on, else the chooser's).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub state: State,
    pub level: u32,
}

/// The rows for a tool. `enchantments` are the registry's ids in order, each with whether the tool takes it;
/// `on` is the tool's own (id, level); `compatible(a, b)` is the registry's compatibility; `locked` is the lock
/// button (validation). With validation on, an item of enchantability 0 shows no rows (`:194-195`).
pub fn rows(
    enchantments: &[(String, bool)],
    on: &[(String, u32)],
    compatible: impl Fn(&str, &str) -> bool,
    enchantable: bool,
    locked: bool,
    level: u32,
) -> Vec<Row> {
    if locked && !enchantable {
        return Vec::new();
    }
    enchantments
        .iter()
        .filter(|(_, takes)| *takes || !locked)
        .map(|(id, _)| {
            if let Some((_, have)) = on.iter().find(|(o, _)| o == id) {
                Row {
                    id: id.clone(),
                    state: State::On,
                    level: *have,
                }
            } else if locked && on.iter().any(|(o, _)| !compatible(o, id)) {
                Row {
                    id: id.clone(),
                    state: State::Conflict,
                    level,
                }
            } else {
                Row {
                    id: id.clone(),
                    state: State::Free,
                    level,
                }
            }
        })
        .collect()
}

/// The chooser after one press, kept in 1 to 10.
pub fn step(level: u32, up: bool) -> u32 {
    if up {
        (level + 1).min(LEVEL_MAX)
    } else {
        level.saturating_sub(1).max(LEVEL_MIN)
    }
}

/// The first row shown for a scroll position of 0 to 1 (`getScrolledSlots`).
pub fn first_row(count: usize, scroll: f32) -> usize {
    if count <= ROWS_SHOWN {
        return 0;
    }
    (scroll * (count - ROWS_SHOWN) as f32 + 0.5) as usize
}

/// The level a click on `row` sends (`toggleSlotEnchantment`): 0 removes an enchantment on the tool, the chooser's
/// level adds a free one, and a conflicting row sends nothing.
pub fn click(row: &Row, level: u32) -> Option<u32> {
    match row.state {
        State::On => Some(0),
        State::Conflict => None,
        State::Free => Some(level),
    }
}

/// The level the server applies: 0 removes, anything else is kept to the chooser's range.
pub fn server_level(level: u32) -> u32 {
    if level == 0 {
        0
    } else {
        level.clamp(LEVEL_MIN, LEVEL_MAX)
    }
}

/// The tool's enchantments after the change: `id` set to `level`, or taken off when `level` is 0.
pub fn with_level(on: &[(String, u32)], id: &str, level: u32) -> Vec<(String, u32)> {
    let mut next: Vec<(String, u32)> = on.iter().filter(|(o, _)| o != id).cloned().collect();
    if level > 0 {
        next.push((id.to_string(), level));
    }
    next
}
