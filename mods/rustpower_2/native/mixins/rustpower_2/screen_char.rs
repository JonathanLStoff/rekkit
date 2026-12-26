fn screen_char(c: char, modifiers: u32, canceled: &mut bool, game: &Game<'_>) {
    // Guards on the open screen: only the rustpower_2 terminal takes characters.
    rekkit_rustpower_2::screens::typed(game, c, modifiers, canceled);
}
