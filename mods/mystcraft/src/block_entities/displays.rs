use crate::blocks::{bookstand, lectern, receptacle};

pub const LINK_BOOK: &str = "mystcraft:linkbook";
const LINKING_ITEMS: &[&str] = &["mystcraft:agebook", "mystcraft:linkbook"];
const LECTERN_ITEMS: &[&str] = &[
    "mystcraft:agebook",
    "mystcraft:linkbook",
    "mystcraft:page",
    "mystcraft:notebook",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Lectern,
    Bookstand,
    Receptacle,
}

pub fn kind(block: &str) -> Option<Kind> {
    match block {
        lectern::ID => Some(Kind::Lectern),
        bookstand::ID => Some(Kind::Bookstand),
        receptacle::ID => Some(Kind::Receptacle),
        _ => None,
    }
}

impl Kind {
    pub fn accepts(self, item: &str) -> bool {
        match self {
            Kind::Lectern => LECTERN_ITEMS.contains(&item),
            Kind::Bookstand => LINKING_ITEMS.contains(&item),
            Kind::Receptacle => item == LINK_BOOK,
        }
    }

    pub fn facing(self, yaw: f32) -> Option<u8> {
        let steps = match self {
            Kind::Lectern => 4,
            Kind::Bookstand => 8,
            Kind::Receptacle => return None,
        };
        let slice = 360.0 / steps as f32;
        let step = ((yaw + 180.0) / slice + 0.5).floor() as i32;
        Some(step.rem_euclid(steps) as u8)
    }

    pub fn takes_back_when_empty_hand(self) -> bool {
        matches!(self, Kind::Receptacle)
    }
}
