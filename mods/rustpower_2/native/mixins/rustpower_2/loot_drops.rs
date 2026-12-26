fn loot_drops(context: &NativeLootDrops<'_>, drops: &mut Vec<ItemStack>, game: &mut Game<'_>) {
    let Some((pos, _)) = context.block.filter(|_| !context.used) else {
        return;
    };
    if context.table.starts_with("rustpower_2:") && game.native_on("rustpower_2") {
        rekkit_rustpower_2::flora::ore_experience(game, pos, context.table, drops);
    }
}
