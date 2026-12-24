fn use_item_on(
    stack: &ItemStack,
    pos: [i32; 3],
    face: [i32; 3],
    claimed: &mut bool,
    game: &mut Game<'_>,
) {
    if *claimed || !stack.item.starts_with("redpower_2:") || !game.native_on("redpower_2") {
        return;
    }
    match stack.item.as_ref() {
        "redpower_2:seed_bag" => {
            *claimed = rekkit_redpower_2::tools::sow(game, stack, pos, face);
        }
        "redpower_2:flax_seeds" => {
            *claimed = rekkit_redpower_2::tools::plant(game, stack, pos, face);
        }
        _ => rekkit_redpower_2::tools::use_on(game, stack, pos, claimed),
    }
}
