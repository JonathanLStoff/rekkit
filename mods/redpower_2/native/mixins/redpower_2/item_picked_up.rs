fn item_picked_up(item: &str, count: u32, canceled: &mut bool, game: &mut Game<'_>) {
    // Guards on the player's items: only a redpower_2 seed bag takes anything.
    if game.native_on("redpower_2") {
        rekkit_redpower_2::tools::picked_up(game, item, count, canceled);
    }
}
