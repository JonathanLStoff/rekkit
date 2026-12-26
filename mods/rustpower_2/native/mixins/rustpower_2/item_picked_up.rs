fn item_picked_up(item: &str, count: u32, canceled: &mut bool, game: &mut Game<'_>) {
    // Guards on the player's items: only a rustpower_2 seed bag takes anything.
    if game.native_on("rustpower_2") {
        rekkit_rustpower_2::tools::picked_up(game, item, count, canceled);
    }
}
