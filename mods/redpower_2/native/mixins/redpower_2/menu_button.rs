fn menu_button(pos: [i32; 3], entity: &mut ModBlockEntity, id: i32, game: &mut Game<'_>) {
    use rekkit_redpower_2::rp2::machine::project_table;
    if entity.id == project_table::BLOCK_ID && id == project_table::EVENT_CRAFT_MANY {
        rekkit_redpower_2::table::craft_many(game, pos, entity);
    } else if entity.id.starts_with("redpower_2:") {
        rekkit_redpower_2::screens::button(entity, id);
    }
}
