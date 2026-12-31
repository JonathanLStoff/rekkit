pub const SAVED: [&str; 3] = ["PlayerPersisted", "OpenBlocks", "givenManual"];

pub fn gives(wanted: bool, had: bool) -> bool {
    wanted && !had
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_gets_one_book() {
        assert!(gives(true, false));
        assert!(!gives(true, true));
        assert!(!gives(false, false));
    }
}
