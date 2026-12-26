fn right_click_block(pos: [i32; 3], canceled: &mut bool, game: &mut Game<'_>) {
    if *canceled || !game.native_on("rustpower_2") {
        return;
    }
    // Guards on the block: only a rustpower_2 computer block, screen or gate acts.
    let sneaking = game.keys.contains(&KeyCode::ShiftLeft);
    *canceled = rekkit_rustpower_2::tools::one_hand(game, pos, |game| {
        rekkit_rustpower_2::computer::click(game, pos, sneaking)
            || rekkit_rustpower_2::tools::click(game, pos)
    });
}
