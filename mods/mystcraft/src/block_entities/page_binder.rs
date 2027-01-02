pub const INPUT: usize = 0;
pub const OUTPUT: usize = 1;
pub const COVER: usize = 2;
pub const BLANK_PAGE: &str = "mystcraft:page";
pub const AGE_BOOK: &str = "mystcraft:agebook";
pub const COVER_ITEMS: [&str; 1] = ["minecraft:leather"];

#[derive(Debug, PartialEq, Eq)]
pub enum BuildError {
    NoTitle,
    NoCover,
    NoPages,
    OutputFull,
}

pub fn accepts(slot: usize, item_id: &str) -> bool {
    match slot {
        INPUT => item_id == BLANK_PAGE,
        COVER => COVER_ITEMS.contains(&item_id),
        _ => false,
    }
}

pub fn check(count: usize, title: &str) -> Result<(), BuildError> {
    if title.trim().is_empty() {
        return Err(BuildError::NoTitle);
    }
    if count == 0 {
        return Err(BuildError::NoPages);
    }
    Ok(())
}
