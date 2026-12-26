fn use_item(stack: &ItemStack, claimed: &mut bool, game: &mut Game<'_>) {
    if *claimed || !stack.item.starts_with("rustpower_2:") || !game.native_on("rustpower_2") {
        return;
    }
    match stack.item.as_ref() {
        "rustpower_2:canvas_bag" => {
            *claimed = true;
        }
        "rustpower_2:seed_bag" => *claimed = rekkit_rustpower_2::tools::fill(game, stack),
        "rustpower_2:battery" | "rustpower_2:battery_powered" => {
            *claimed = rekkit_rustpower_2::tools::recharge(game, stack);
        }
        _ => *claimed = rekkit_rustpower_2::tools::dip(game, stack),
    }
}
