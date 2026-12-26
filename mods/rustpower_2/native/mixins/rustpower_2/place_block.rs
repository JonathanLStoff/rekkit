fn place_block(pos: [i32; 3], game: &mut Game<'_>) {
    if game.native_on("rustpower_2") {
        // Only acts on a `rustpower_2:` block with a `facing` of its own.
        rekkit_rustpower_2::tools::orient(game, pos);
        rekkit_rustpower_2::tubes::join(game, pos);
        rekkit_rustpower_2::pipes::join(game, pos);
    }
}
