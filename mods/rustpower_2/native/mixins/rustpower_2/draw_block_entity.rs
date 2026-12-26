fn draw_block_entity(
    game: &Game<'_>,
    pos: [i32; 3],
    block: &str,
    entity: &ModBlockEntity,
    draw: &mut BlockEntityDraw,
) {
    if block.starts_with("rustpower_2:") {
        let back = game.native_block_property(pos, "facing");
        let back = back.as_deref().unwrap_or("south");
        rekkit_rustpower_2::pointers::draw(game, entity, back, draw);
        rekkit_rustpower_2::pipes::draw(game, pos, entity, back, draw);
        rekkit_rustpower_2::tubes::draw(game, entity, draw);
    }
}
