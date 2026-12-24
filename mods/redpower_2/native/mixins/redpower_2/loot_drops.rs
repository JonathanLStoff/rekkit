fn loot_drops(context: &NativeLootDrops<'_>, drops: &mut Vec<ItemStack>, game: &mut Game<'_>) {
    let Some((pos, _)) = context.block.filter(|_| !context.used) else {
        return;
    };
    if context.table.starts_with("redpower_2:") && game.native_on("redpower_2") {
        rekkit_redpower_2::flora::ore_experience(game, pos, context.table, drops);
    }
}
