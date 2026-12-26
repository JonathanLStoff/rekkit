fn container_viewers(dimension: &str, pos: [i32; 3], viewers: u32, game: &mut Game<'_>) {
    // Guards on the block: only a rustpower_2 project table does anything.
    if game.native_on("rustpower_2") && dimension == game.dim.id() {
        rekkit_rustpower_2::table::viewers(game, pos, viewers);
    }
}
