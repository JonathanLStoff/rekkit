pub const ITEM: &str = "openblocks:hangglider";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Click {
    TakeOut,
    PutAway,
}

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
