fn use_item_on(
    stack: &ItemStack,
    pos: [i32; 3],
    face: [i32; 3],
    claimed: &mut bool,
    game: &mut Game<'_>,
) {
    if *claimed || !stack.item.starts_with("rustpower_2:") || !game.native_on("rustpower_2") {
        return;
    }
    match stack.item.as_ref() {
        "rustpower_2:seed_bag" => {
            *claimed = rekkit_rustpower_2::tools::sow(game, stack, pos, face);
        }
        "rustpower_2:flax_seeds" => {
            *claimed = rekkit_rustpower_2::tools::plant(game, stack, pos, face);
        }
        _ => rekkit_rustpower_2::tools::use_on(game, stack, pos, claimed),
    }
}
