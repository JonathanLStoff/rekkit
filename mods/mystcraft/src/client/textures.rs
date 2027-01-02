pub const BOOK_COVER: &str = "mystcraft:gui/bookui_cover";
pub const PAGE_PARCHMENT: &str = "mystcraft:gui/bookui_page_l";
pub const PAGE_PARCHMENT_PART: [f32; 4] = [156.0, 0.0, 30.0, 40.0];
pub const SYMBOL_SHEET: &str = "mystcraft:gui/symbolcomponents";
pub const SYMBOL_CELL: f32 = 64.0;
const SYMBOL_COLUMNS: u32 = 8;

pub fn cell_part(cell: u8) -> [f32; 4] {
    let cell = u32::from(cell);
    [
        (cell % SYMBOL_COLUMNS) as f32 * SYMBOL_CELL,
        (cell / SYMBOL_COLUMNS) as f32 * SYMBOL_CELL,
        SYMBOL_CELL,
        SYMBOL_CELL,
    ]
}
