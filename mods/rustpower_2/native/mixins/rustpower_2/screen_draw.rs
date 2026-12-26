fn screen_draw(block: &str, data: &[i32], batch: &mut HudBatch, origin: [f32; 2], game: &Game<'_>) {
    if block.starts_with("rustpower_2:") {
        rekkit_rustpower_2::screens::draw(game, block, data, batch, origin);
        if block == rekkit_rustpower_2::rp2::machine::project_table::BLOCK_ID {
            rekkit_rustpower_2::table::ghosts(game, batch, origin);
        }
    }
}
