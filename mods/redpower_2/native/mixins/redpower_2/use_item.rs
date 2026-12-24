fn use_item(stack: &ItemStack, claimed: &mut bool, game: &mut Game<'_>) {
    if *claimed || !stack.item.starts_with("redpower_2:") || !game.native_on("redpower_2") {
        return;
    }
    match stack.item.as_ref() {
        "redpower_2:canvas_bag" => {
            *claimed = true;
        }
        "redpower_2:seed_bag" => *claimed = rekkit_redpower_2::tools::fill(game, stack),
        "redpower_2:battery" | "redpower_2:battery_powered" => {
            *claimed = rekkit_redpower_2::tools::recharge(game, stack);
        }
        _ => *claimed = rekkit_redpower_2::tools::dip(game, stack),
    }
}
