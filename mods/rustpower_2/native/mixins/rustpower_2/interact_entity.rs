fn interact_entity(
    entity: i32,
    kind: &str,
    stack: Option<&ItemStack>,
    claimed: &mut bool,
    game: &mut Game<'_>,
) {
    let dye = stack.is_some_and(|s| s.item.as_ref() == "rustpower_2:indigo_dye");
    if *claimed || !dye || kind != "minecraft:sheep" || !game.native_on("rustpower_2") {
        return;
    }
    *claimed = rekkit_rustpower_2::tools::dye_sheep(game, entity);
}
