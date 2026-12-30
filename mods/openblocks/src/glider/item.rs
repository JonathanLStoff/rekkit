//! The hang glider's item (`ItemHangGlider`): a click takes the glider out or puts it away.

pub const ITEM: &str = "openblocks:hangglider";

/// What a click does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    TakeOut,
    PutAway,
}

/// `is_out` is whether the player's glider is there, not whether one ever was.
pub fn click(is_out: bool) -> Click {
    if is_out {
        Click::PutAway
    } else {
        Click::TakeOut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_alternate() {
        assert_eq!(click(false), Click::TakeOut);
        assert_eq!(click(true), Click::PutAway);
    }
}
