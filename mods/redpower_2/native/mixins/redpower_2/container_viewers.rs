fn container_viewers(dimension: &str, pos: [i32; 3], viewers: u32, game: &mut Game<'_>) {
    // Guards on the block: only a redpower_2 project table does anything.
    if game.native_on("redpower_2") && dimension == game.dim.id() {
        rekkit_redpower_2::table::viewers(game, pos, viewers);
    }
}
