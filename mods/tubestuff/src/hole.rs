use std::ops::Range;

pub const PAGE_SLOTS: usize = 78;
pub const COLUMNS: usize = 13;
pub const ROWS: usize = 6;
pub const MAX_PAGES: usize = 16;
pub const PLACES: usize = PAGE_SLOTS * MAX_PAGES;
pub const PREVIOUS: i32 = 3;
pub const NEXT: i32 = 4;

pub fn used<T>(places: &[Option<T>]) -> usize {
    places
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |at| at + 1)
}

pub fn pages(used: usize) -> usize {
    (used / PAGE_SLOTS + 1).min(MAX_PAGES)
}

pub fn clamp_page(page: usize, pages: usize) -> usize {
    page.min(pages.saturating_sub(1))
}

pub fn stepped(page: usize, pages: usize, button: i32) -> usize {
    match button {
        PREVIOUS => clamp_page(page.saturating_sub(1), pages),
        NEXT => clamp_page(page + 1, pages),
        _ => clamp_page(page, pages),
    }
}

pub fn region(page: usize) -> Range<usize> {
    page * PAGE_SLOTS..(page + 1) * PAGE_SLOTS
}

pub fn label(page: usize, pages: usize) -> String {
    format!("Page {} of {}", page + 1, pages)
}

pub fn page_slot_position(at: usize) -> [f32; 2] {
    [
        5.0 + 18.0 * (at % COLUMNS) as f32,
        4.0 + 18.0 * (at / COLUMNS) as f32,
    ]
}

pub fn turn<T>(stored: &mut [Option<T>], live: &mut [Option<T>], from: usize, to: usize) {
    let (from, to) = (region(from).start, region(to).start);
    for (k, slot) in live.iter_mut().enumerate() {
        stored[from + k] = slot.take();
    }
    for (k, slot) in live.iter_mut().enumerate() {
        *slot = stored[to + k].take();
    }
}
