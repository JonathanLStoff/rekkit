fn screen_key(key: &str, modifiers: u32, canceled: &mut bool, game: &Game<'_>) {
    // Guards on the open screen: only the rustpower_2 terminal takes keys.
    rekkit_rustpower_2::screens::key(game, key, modifiers, canceled);
}
