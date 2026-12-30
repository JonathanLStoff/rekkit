//! The info book each player finds at the first join (`EntityEventHandler.onEntityJoinWorld`).

/// Where the player's file says that they have had it: the compound that outlives a death, the
/// mod's own in it, and the flag.
pub const SAVED: [&str; 3] = ["PlayerPersisted", "OpenBlocks", "givenManual"];

/// Whether a player who joins gets a book. `wanted` is the setting `features.infoBook`.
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
