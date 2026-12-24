fn destroy_block(pos: [i32; 3], canceled: &mut bool, game: &mut Game<'_>) {
    if !*canceled && game.native_on("redpower_2") {
        // Guards on the held item: only a redpower_2 sickle does anything.
        rekkit_redpower_2::tools::harvest(game, pos);
        rekkit_redpower_2::world::spill(game, pos);
    }
}
